//! Does in an Odoo database what a user does with invoices and entries.
//!
//! ```text
//! od-edit "<connection string>" <user id> <Python 3 minor> <actions>
//! ```
//!
//! `actions` is a file with a JSON array per line, as
//! [`Action::parse`](od_invoice::Action::parse) reads it. Each is a transaction
//! of its own, and one line says what became of it: `done` with the ids, or why
//! nothing was done. The exit status is 1 when any was not done.
//!
//! `--take-back-ids` sets the sequences back after an action that was not done.
//! That is for comparing with Odoo, on a database that nobody else uses.
//! `--today <date>` says which day it is, for comparing with what Odoo did then.
//! `--filestore <directory>` is where Odoo keeps the files of this database.
//! `--record <file>` writes down every statement with its answer.

use std::io::Write;
use std::process::ExitCode;

use od_invoice::transcript::asked;
use od_invoice::{observe, Action, Context};
use postgres::{Client, NoTls};
use ruff_python_polyfill::Date;
use serde_json::{json, Value as Json};

const USAGE: &str = "usage: od-edit [--take-back-ids] [--today <date>] [--filestore <directory>] [--record <file>] \
                     <connection string> <user id> <Python 3 minor> <actions>";

fn run(mut args: &[String]) -> Result<bool, String> {
    let (mut take_back, mut on, mut record_to) = (false, None, None);
    let mut filestore = None;
    loop {
        args = match args {
            [flag, rest @ ..] if flag == "--take-back-ids" => {
                take_back = true;
                rest
            }
            [flag, day, rest @ ..] if flag == "--today" => {
                on = Some(day);
                rest
            }
            [flag, path, rest @ ..] if flag == "--filestore" => {
                // It is read for as long as this runs.
                let path: &'static std::path::Path =
                    Box::leak(std::path::PathBuf::from(path).into_boxed_path());
                filestore = Some(path);
                rest
            }
            [flag, path, rest @ ..] if flag == "--record" => {
                record_to = Some(path);
                rest
            }
            _ => break,
        };
    }
    let [url, user, minor, path] = args else {
        return Err(USAGE.to_owned());
    };
    let user: i32 = user.parse().map_err(|_| "the user is an id")?;
    let python_minor = minor
        .parse()
        .map_err(|_| "the Python version is a number")?;
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let parse = |line: &str| {
        let json: Json = serde_json::from_str(line).map_err(|e| format!("{e}: {line}"))?;
        let action = Action::parse(&json).ok_or_else(|| format!("no action: {line}"))?;
        Ok((json, action))
    };
    let actions: Vec<(Json, Action)> = text.lines().map(parse).collect::<Result<_, String>>()?;
    let mut record = None;
    if let Some(to) = record_to {
        // It would be emptied.
        if is_same_file(to, path) {
            return Err(format!("{to} has the actions"));
        }
        record = Some(std::fs::File::create(to).map_err(|e| format!("{to}: {e}"))?);
    }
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
    let today = on.unwrap_or(&today);
    let context = Context {
        user,
        today: Date::parse(today).map_err(|e| e.to_string())?,
        python_minor,
        filestore,
    };
    let mut all = true;
    for (given, action) in &actions {
        let ids = if take_back {
            taken(&mut client)?
        } else {
            Vec::new()
        };
        let mut tx = client
            .build_transaction()
            .isolation_level(postgres::IsolationLevel::RepeatableRead)
            .start()
            .map_err(|e| e.to_string())?;
        let mut statements = Vec::new();
        let done = observe(&mut tx, context, action, |sql, answer| {
            if record.is_some() {
                statements.push(asked(sql, answer));
            }
        });
        let shown = match &done {
            Ok(ids) => format!("done\t{}", json!(ids)),
            Err(e) => e.to_string().replace('\n', " | "),
        };
        let mut written = Ok(());
        if let Some(file) = &mut record {
            let step = json!({ "action": given, "user": user, "today": today, "python": python_minor, "asked": statements, "answer": shown });
            written = writeln!(file, "{step}").map_err(|e| format!("the record: {e}"));
        }
        if let Err(e) = written {
            tx.rollback().map_err(|e| e.to_string())?;
            give_back(&mut client, &ids)?;
            return Err(e);
        }
        let kept = match done {
            Ok(_) => tx.commit().map_err(|e| format!("unsupported: {e}")),
            Err(_) => tx
                .rollback()
                .map_err(|e| e.to_string())
                .and(Err(shown.clone())),
        };
        match kept {
            Ok(()) => println!("{shown}"),
            Err(why) => {
                println!("{why}");
                give_back(&mut client, &ids)?;
                all = false;
            }
        }
    }
    Ok(all)
}

/// Whether two paths lead to one file, which may not be there yet.
fn is_same_file(a: &str, b: &str) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let id = |path| std::fs::metadata(path).map(|m| (m.dev(), m.ino())).ok();
        id(a).is_some() && id(a) == id(b)
    }
    #[cfg(not(unix))]
    {
        let real = |path| std::fs::canonicalize(path).ok();
        real(a).is_some() && real(a) == real(b)
    }
}

/// How far each sequence is: its last value, and whether anybody had it.
fn taken(client: &mut Client) -> Result<Vec<(String, i64, bool)>, String> {
    let all = "SELECT string_agg(format('SELECT %L::text, last_value, is_called FROM %I',
            sequencename, sequencename), ' UNION ALL ')
          FROM pg_sequences WHERE schemaname = current_schema";
    let all = client.query_one(all, &[]).map_err(|e| e.to_string())?;
    let Some(all) = all.get::<_, Option<String>>(0) else {
        return Ok(Vec::new());
    };
    let rows = client.query(&all, &[]).map_err(|e| e.to_string())?;
    Ok(rows
        .iter()
        .map(|r| (r.get(0), r.get(1), r.get(2)))
        .collect())
}

fn give_back(client: &mut Client, sequences: &[(String, i64, bool)]) -> Result<(), String> {
    let now = taken(client)?;
    for (name, last, used) in sequences.iter().filter(|known| !now.contains(known)) {
        client
            .execute(
                "SELECT setval($1::text::regclass, $2, $3)",
                &[name, last, used],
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
