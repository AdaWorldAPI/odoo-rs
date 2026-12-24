//! Edits draft invoices in an Odoo database.
//!
//! ```text
//! od-edit "<connection string>" <user id> <Python 3 minor> <edits>
//! ```
//!
//! `edits` is a file with a JSON array per line: the id of a move, what is
//! written to it, and the commands on its invoice lines, `["create", {...}]`,
//! `["update", id, {...}]` or `["delete", id]`. For a new invoice it is
//! `{"company": id}`, its values and a list with the values of each line.
//! `["post", [ids]]` posts drafts together, `["reset", [ids]]` makes them drafts
//! again, `["cancel", [ids]]` cancels them. `["reconcile", [ids]]` reconciles
//! journal items, `["unreconcile", [ids]]` undoes that. Each line is a
//! transaction of its own. The exit status is 1 when any was not made.
//!
//! `--take-back-ids`, before the other arguments, sets the sequences back after
//! a change that was not made. That is for comparing with Odoo, on a database
//! that nobody else uses.

use std::process::ExitCode;

use od_invoice::pg::{
    cancel, create, decode_json, edit, post, reconcile, reset, unreconcile, Context, EditError,
};
use od_invoice::Change;
use postgres::{Client, NoTls};
use ruff_python_polyfill::Date;
use serde_json::Value as Json;

enum Edit {
    New(i32, Json, Vec<Json>),
    Old(i32, Json, Vec<Change>),
    Post(Vec<i32>),
    State(Step, Vec<i32>),
}

/// [`reset`], [`cancel`], [`reconcile`] or [`unreconcile`].
type Step = fn(&mut postgres::Transaction<'_>, Context, &[i32]) -> Result<(), EditError>;

fn change(command: &Json) -> Option<Change> {
    let id = || command.get(1)?.as_i64();
    Some(match command.get(0)?.as_str()? {
        "create" => Change::Create(decode_json(command.get(1)?)),
        "update" => Change::Update(id()?, decode_json(command.get(2)?)),
        "delete" => Change::Delete(id()?),
        _ => return None,
    })
}

fn parse(line: &str) -> Option<Edit> {
    let line: Json = serde_json::from_str(line).ok()?;
    let id = |of: &Json| i32::try_from(of.as_i64()?).ok();
    if let Some(step) = line.get(0)?.as_str() {
        let ids = line.get(1)?.as_array()?.iter().map(id);
        let ids: Vec<i32> = ids.collect::<Option<_>>()?;
        if ids.is_empty() {
            return None;
        }
        return Some(match step {
            "post" => Edit::Post(ids),
            "reset" => Edit::State(reset, ids),
            "cancel" => Edit::State(cancel, ids),
            "reconcile" => Edit::State(reconcile, ids),
            "unreconcile" => Edit::State(unreconcile, ids),
            _ => return None,
        });
    }
    if let Some(company) = line.get(0)?.get("company") {
        let lines = line.get(2)?.as_array()?.clone();
        return Some(Edit::New(id(company)?, line.get(1)?.clone(), lines));
    }
    let id = id(line.get(0)?)?;
    let changes = line
        .get(2)?
        .as_array()?
        .iter()
        .map(change)
        .collect::<Option<_>>()?;
    Some(Edit::Old(id, line.get(1)?.clone(), changes))
}

fn run(args: &[String]) -> Result<bool, String> {
    let (take_back, args) = match args {
        [flag, rest @ ..] if flag == "--take-back-ids" => (true, rest),
        args => (false, args),
    };
    let [url, user, minor, path] = args else {
        let usage =
            "od-edit [--take-back-ids] <connection string> <user id> <Python 3 minor> <edits>";
        return Err(format!("usage: {usage}"));
    };
    let user: i32 = user.parse().map_err(|_| "the user is an id")?;
    let python_minor = minor
        .parse()
        .map_err(|_| "the Python version is a number")?;
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let edits: Vec<Edit> = text
        .lines()
        .map(|line| parse(line).ok_or_else(|| format!("no edit: {line}")))
        .collect::<Result<_, _>>()?;
    let mut client = Client::connect(url, NoTls).map_err(|e| format!("cannot connect: {e}"))?;
    let today: String = client
        // The day is the user's.
        .query_one(
            "SELECT (now() AT TIME ZONE COALESCE(
               (SELECT NULLIF(p.tz, '') FROM res_users u JOIN res_partner p ON p.id = u.partner_id WHERE u.id = $1),
               'UTC'))::date::text",
            &[&user],
        )
        .map_err(|e| e.to_string())?
        .get(0);
    let poster = od_posting::Context {
        today: today.parse().map_err(|_| "the day is no date")?,
        uid: user,
        // As in Odoo's shell, which is not asked for rights either.
        can_review: true,
    };
    let today = Date::parse(&today).map_err(|e| e.to_string())?;
    let context = Context {
        user,
        today,
        python_minor,
    };
    let mut all = true;
    for change in edits {
        let ids = if take_back {
            taken(&mut client)?
        } else {
            Vec::new()
        };
        if let Edit::Post(moves) = change {
            let mut tx = client.transaction().map_err(|e| e.to_string())?;
            let done = post(&mut tx, context, &poster, &moves);
            let done = done.and_then(|_| tx.commit().map_err(od_posting::PostError::Db));
            match done {
                Ok(()) => println!("{}\tposted", moves[0]),
                Err(e) => {
                    println!("{}\t{}", moves[0], e.to_string().replace('\n', " | "));
                    give_back(&mut client, &ids)?;
                    all = false;
                }
            }
            continue;
        }
        let mut tx = client.transaction().map_err(|e| e.to_string())?;
        let (id, done) = match change {
            Edit::Old(id, values, changes) => {
                let done = edit(&mut tx, context, id, &decode_json(&values), changes);
                (id, done.map(|()| format!("{id}\tedited")))
            }
            Edit::New(company, values, lines) => {
                let lines = lines.iter().map(decode_json).collect();
                let done = create(&mut tx, context, company, &decode_json(&values), lines);
                (0, done.map(|id| format!("{id}\tcreated")))
            }
            Edit::State(step, of) => {
                let done = step(&mut tx, context, &of);
                (of[0], done.map(|()| format!("{}\tdone", of[0])))
            }
            Edit::Post(_) => continue,
        };
        let done = done.and_then(|text| {
            tx.commit()?;
            Ok::<_, EditError>(text)
        });
        match done {
            Ok(text) => println!("{text}"),
            Err(e) => {
                println!("{id}\t{}", e.to_string().replace('\n', " | "));
                give_back(&mut client, &ids)?;
                all = false;
            }
        }
    }
    Ok(all)
}

/// How far the sequences are that a change takes ids from.
fn taken(client: &mut Client) -> Result<Vec<(String, Option<i64>)>, String> {
    let rows = client.query(
        "SELECT sequencename::text, last_value FROM pg_sequences
          WHERE schemaname = current_schema AND sequencename = ANY($1)",
        &[&vec![
            "account_analytic_line_id_seq",
            "account_full_reconcile_id_seq",
            "account_move_id_seq",
            "account_move_line_id_seq",
            "account_partial_reconcile_id_seq",
        ]],
    );
    let rows = rows.map_err(|e| e.to_string())?;
    Ok(rows.iter().map(|r| (r.get(0), r.get(1))).collect())
}

fn give_back(client: &mut Client, sequences: &[(String, Option<i64>)]) -> Result<(), String> {
    for (name, last) in sequences {
        let used = last.is_some();
        client
            .execute(
                "SELECT setval($1::text::regclass, $2, $3)",
                &[name, &last.unwrap_or(1), &used],
            )
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
