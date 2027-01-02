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
//! `--near` keeps tables in lance-graph's lanes and reads from there what nobody
//! wrote, `--near=compare` asks PostgreSQL for each of these answers too, and
//! fails where it says something else.
//! `--kept` keeps what is read of modules, models, fields and rights until Odoo says
//! that it changed, `--kept=compare` asks PostgreSQL for each of these answers too.
//! `--ask` takes a method of a move, ids and keywords per line instead,
//! `["name", [1], {"product": {"records": ["product.product", [2]]}}, null]`,
//! or no ids and at the end where a form for a new move is open,
//! `{"company": 1, "context": {"default_move_type": "out_invoice"}}`.
//! It calls it, says what it gave and what the moves and their items are then,
//! and takes everything back. That is for comparing with
//! Odoo (`scripts/oracle/method_parity.sh`, `rules_parity.sh`), on a database nobody
//! else uses. With `--near` what it reads comes from the lanes too.
//!
//! `od-edit --print <directory> <documents>` needs no database: it prints documents
//! that Odoo rendered, `{"html": "...", "paper": [210, 297, 45, 10, 40, 20]}` a line,
//! the paper in millimetres with its margins from the top clockwise. Each is a PDF by
//! the number of its line, or a line here says why there is none.

use std::io::Write;
use std::process::ExitCode;
use std::sync::{Arc, Mutex, MutexGuard};

use od_invoice::print::{self, Paper};
use od_invoice::transcript::asked;
use od_invoice::{ask, observe_near, Action, ActionError, Context, Kept, Near, Servers};
use postgres::{Client, NoTls};
use ruff_python_polyfill::Date;
use serde_json::{json, Value as Json};

const USAGE: &str = "usage: od-edit [--ask] [--near[=compare]] [--kept[=compare]] [--take-back-ids] [--today <date>] [--filestore <directory>] [--offline | --peppol-answers] [--record <file>] \
                     <connection string> <user id> <Python 3 minor> <actions>\n\
                     or od-edit --print <directory> <documents>";

/// Print the documents of a file.
fn print_all(to: &str, documents: &str) -> Result<bool, String> {
    let text = std::fs::read_to_string(documents).map_err(|e| format!("{documents}: {e}"))?;
    let mut all = true;
    for (number, line) in text.lines().enumerate() {
        let wrong = || format!("{documents}:{}: no document", number + 1);
        let json: Json = serde_json::from_str(line).map_err(|_| wrong())?;
        let html = json["html"].as_str().ok_or_else(wrong)?;
        let paper: Vec<f64> = serde_json::from_value(json["paper"].clone()).map_err(|_| wrong())?;
        let [width, height, top, right, bottom, left] = paper[..] else {
            return Err(wrong());
        };
        let paper = Paper {
            width,
            height,
            top,
            right,
            bottom,
            left,
        };
        let path = std::path::Path::new(to).join(format!("{number}.pdf"));
        let failed = |e| format!("{}: {e}", path.display());
        match print::pdf(html, &paper) {
            Ok(pdf) => std::fs::write(&path, pdf).map_err(failed)?,
            Err(why) => {
                // One of an earlier run is not of this document.
                match std::fs::remove_file(&path) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(failed(e)),
                    _ => {}
                }
                all = false;
                println!("{number}\t{why}");
            }
        }
    }
    Ok(all)
}

/// For a comparison: what the server of the Peppol network says of a number, one of five things
/// by what its characters add up to. `scripts/oracle/form_odoo.py` has Odoo told the same.
fn peppol(url: &str) -> Result<(u16, String), String> {
    let of = |name: &str| {
        let part = url
            .split(['?', '&'])
            .find_map(|part| part.strip_prefix(name));
        part.unwrap_or_default()
            .replace('+', " ")
            .replace("%3A", ":")
    };
    let (number, formats) = (of("peppol_identifier="), of("formats=").replace("%23", "#"));
    let formats: Vec<&str> = formats.split("%2C").collect();
    let service = |formats: &[&str]| {
        let services = json!([{ "href": "", "document_id": "", "formats": formats }]);
        let found = json!({ "result": { "identifier": number, "services": services } });
        Ok((200, found.to_string()))
    };
    match number.bytes().map(u32::from).sum::<u32>() % 5 {
        0 => service(&formats),
        1 => service(&formats[..1]),
        2 => Ok((200, json!({ "error": { "code": "NOT_FOUND" } }).to_string())),
        3 => Ok((502, "<html>".to_owned())),
        _ => Err("no answer".to_owned()),
    }
}

fn run(mut args: &[String]) -> Result<bool, String> {
    let (mut take_back, mut on, mut record_to) = (false, None, None);
    let (mut filestore, mut near) = (None, None::<Near>);
    let mut kept = None::<&'static Kept>;
    let (mut asks, mut servers) = (false, Servers::Unasked);
    if let [flag, to, documents] = args {
        if flag == "--print" {
            return print_all(to, documents);
        }
    }
    loop {
        args = match args {
            [flag, rest @ ..] if flag == "--ask" => {
                asks = true;
                rest
            }
            [flag, rest @ ..] if flag == "--near" || flag == "--near=compare" => {
                let hot = od_lanes::Hot::new(flag != "--near");
                near = Some(Arc::new(Mutex::new(hot)));
                rest
            }
            [flag, rest @ ..] if flag == "--kept" || flag == "--kept=compare" => {
                kept = Some(Box::leak(Box::new(Kept::new(flag != "--kept"))));
                rest
            }
            [flag, rest @ ..] if flag == "--offline" => {
                servers = Servers::Unreachable;
                rest
            }
            [flag, rest @ ..] if flag == "--peppol-answers" => {
                servers = Servers::Peppol(peppol);
                rest
            }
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
    if asks && record_to.is_some() {
        return Err("--ask records nothing".to_owned());
    }
    let parse = |line: &str| {
        let json: Json = serde_json::from_str(line).map_err(|e| format!("{e}: {line}"))?;
        let action = Action::parse(&json).ok_or_else(|| format!("no action: {line}"))?;
        Ok((json, action))
    };
    let actions = match asks {
        true => Vec::new(),
        false => text.lines().map(parse).collect::<Result<_, String>>()?,
    };
    // Only now, for it empties a recording that is there.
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
        near: None,
        kept,
        servers,
        sends: true,
    };
    if asks {
        // It is there for as long as this runs.
        let near = near.map(|near| &*Box::leak(Box::new(near)));
        let all = answer(&mut client, Context { near, ..context }, &text)?;
        if let Some(near) = near {
            eprintln!("NEAR {:?}", held(near)?.counts);
        }
        return Ok(all);
    }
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
        if let Some(near) = &near {
            let begun = held(near)?.begin(&mut tx);
            begun.map_err(|e| format!("the lanes: {e}"))?;
        }
        let mut statements = Vec::new();
        let done = observe_near(&mut tx, context, near.as_ref(), action, |sql, answer| {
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
            let step = json!({ "action": given, "user": user, "today": today, "python": python_minor, "filestore": filestore.is_some(), "asked": statements, "answer": shown });
            written = writeln!(file, "{step}").map_err(|e| format!("the record: {e}"));
        }
        if let Err(e) = written {
            tx.rollback().map_err(|e| e.to_string())?;
            give_back(&mut client, &ids)?;
            return Err(e);
        }
        if let (Some(near), Ok(_)) = (&near, &done) {
            let ending = held(near)?.ending(&mut tx);
            ending.map_err(|e| format!("the lanes: {e}"))?;
        }
        let kept = match done {
            Ok(_) => tx.commit().map_err(|e| format!("unsupported: {e}")),
            Err(_) => tx
                .rollback()
                .map_err(|e| e.to_string())
                .and(Err(shown.clone())),
        };
        if let Some(near) = &near {
            let mut tx = client.transaction().map_err(|e| e.to_string())?;
            let mut hot = held(near)?;
            let told = match kept {
                Ok(()) => hot.committed(&mut tx),
                Err(_) => hot.taken_back(&mut tx),
            };
            told.map_err(|e| format!("the lanes: {e}"))?;
        }
        match kept {
            Ok(()) => println!("{shown}"),
            Err(why) => {
                println!("{why}");
                give_back(&mut client, &ids)?;
                all = false;
            }
        }
    }
    if let Some(near) = &near {
        let hot = held(near)?;
        eprintln!("NEAR {:?}", hot.counts);
        for slag in &hot.slag {
            eprintln!("SLAG {slag:?}");
        }
    }
    Ok(all)
}

fn held(near: &Near) -> Result<MutexGuard<'_, od_lanes::Hot>, String> {
    near.lock().map_err(|e| e.to_string())
}

/// What all moves and their items are, without the times of day, and of the
/// token of a move's page, which is random, whether there is one. A new one has
/// the same id in Odoo, since every sequence is set back after a call.
const STATE: &str = "SELECT md5(COALESCE(string_agg(row, '|' ORDER BY of, id), '')) FROM (
    SELECT 'move' AS of, id, ((to_jsonb(m) - '{create_date,write_date}'::text[]) || jsonb_build_object('access_token', access_token <> ''))::text AS row FROM account_move m
    UNION ALL
    SELECT 'line', id, (to_jsonb(l) - '{create_date,write_date}'::text[])::text FROM account_move_line l) rows";

/// Call each method of `--ask` in a transaction that is taken back.
fn answer(client: &mut Client, context: Context, text: &str) -> Result<bool, String> {
    let mut all = true;
    for line in text.lines() {
        type Asked = (
            String,
            Vec<i32>,
            serde_json::Map<String, Json>,
            Option<od_invoice::On>,
        );
        let (name, ids, keywords, on): Asked =
            serde_json::from_str(line).map_err(|e| format!("{e}: {line}"))?;
        let sequences = taken(client)?;
        let mut tx = client
            .build_transaction()
            .isolation_level(postgres::IsolationLevel::RepeatableRead)
            .start()
            .map_err(|e| e.to_string())?;
        if let Some(near) = context.near {
            let mut hot = held(near)?;
            // The question is asked once, and its table is in the lanes for it.
            if let Some((model, _)) = name.rsplit_once('.') {
                hot.wants(&od_lanes::table_of(model));
            }
            hot.begin(&mut tx).map_err(|e| format!("the lanes: {e}"))?;
        }
        let said = match ask(&mut tx, context, &ids, &name, &keywords, on.as_ref()) {
            Ok(gave) => {
                let state = tx.query_one(STATE, &[]).map_err(|e| e.to_string())?;
                json!(["gave", gave, state.get::<_, String>(0)])
            }
            Err(ActionError::Refused(e)) => json!(["raised", e.kind.to_string(), e.message]),
            Err(ActionError::Unsupported(why)) => {
                all = false;
                json!(["unsupported", why])
            }
        };
        tx.rollback().map_err(|e| e.to_string())?;
        give_back(client, &sequences)?;
        println!("{}", json!([name, ids, said]));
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
