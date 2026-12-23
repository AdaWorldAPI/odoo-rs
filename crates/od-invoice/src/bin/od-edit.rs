//! Edits draft invoices in an Odoo database.
//!
//! ```text
//! od-edit "<connection string>" <user id> <Python 3 minor> <edits>
//! ```
//!
//! `edits` is a file with a JSON array per line: the id of a move, what is
//! written to it, and the commands on its invoice lines, `["create", {...}]`,
//! `["update", id, {...}]` or `["delete", id]`. Each line is a transaction of
//! its own. The exit status is 1 when any was not made.

use std::process::ExitCode;

use od_invoice::pg::{decode_json, edit, Context, EditError};
use od_invoice::Change;
use postgres::{Client, NoTls};
use ruff_python_polyfill::Date;
use serde_json::Value as Json;

type Edit = (i32, Json, Vec<Change>);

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
    let id = i32::try_from(line.get(0)?.as_i64()?).ok()?;
    let changes = line
        .get(2)?
        .as_array()?
        .iter()
        .map(change)
        .collect::<Option<_>>()?;
    Some((id, line.get(1)?.clone(), changes))
}

fn run(args: &[String]) -> Result<bool, String> {
    let [url, user, minor, path] = args else {
        return Err("usage: od-edit <connection string> <user id> <Python 3 minor> <edits>".into());
    };
    let user = user.parse().map_err(|_| "the user is an id")?;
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
        .query_one("SELECT (now() AT TIME ZONE 'UTC')::date::text", &[])
        .map_err(|e| e.to_string())?
        .get(0);
    let today = Date::parse(&today).map_err(|e| e.to_string())?;
    let context = Context {
        user,
        today,
        python_minor,
    };
    let mut all = true;
    for (id, values, changes) in edits {
        let mut tx = client.transaction().map_err(|e| e.to_string())?;
        let done = edit(&mut tx, context, id, &decode_json(&values), changes)
            .and_then(|()| tx.commit().map_err(EditError::from));
        match done {
            Ok(()) => println!("{id}\tedited"),
            Err(e) => {
                println!("{id}\t{}", e.to_string().replace('\n', " | "));
                all = false;
            }
        }
    }
    Ok(all)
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
