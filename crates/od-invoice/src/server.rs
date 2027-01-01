//! The transaction behind the records. Compiled code cannot borrow it, so it
//! runs in a thread of its own and asks for every statement.

use std::error::Error;
use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

use chrono::NaiveDate;
use od_orm::database::{Cell, Database, Failure, Rows};
use postgres::types::{FromSql, Kind, Type};
use postgres::Transaction;

/// Methods call each other deeply, and a debug build needs much for each.
pub(crate) const STACK: usize = 512 << 20;

/// What compiled code asks for: the answer to a statement, or a file of Odoo's
/// filestore.
enum Ask {
    Sql(String),
    File(String),
    /// A file to keep there, or one that nothing has any more.
    Keep(String, Option<Vec<u8>>),
    /// The program is done, or gone.
    Done,
}

/// Says that the program is done, also when it panics. What it leaves behind
/// does not: objects that hold each other are never dropped, and one of them
/// may hold the side that asks.
struct Done(Sender<Ask>);

impl Drop for Done {
    fn drop(&mut self) {
        // Nobody has to listen any more.
        let _ = self.0.send(Ask::Done);
    }
}

struct Remote {
    ask: Sender<Ask>,
    answer: Receiver<Result<Rows, Failure>>,
    has_files: bool,
}

impl Remote {
    fn asked(&self, ask: Ask) -> Result<Rows, Failure> {
        let gone = |what: String| Failure {
            state: String::new(),
            message: what,
        };
        self.ask.send(ask).map_err(|e| gone(e.to_string()))?;
        self.answer.recv().map_err(|e| gone(e.to_string()))?
    }
}

impl Database for Remote {
    fn query(&self, sql: &str) -> Result<Rows, Failure> {
        self.asked(Ask::Sql(sql.to_owned()))
    }

    fn file(&self, name: &str) -> Result<Option<String>, Failure> {
        Ok(contents(&self.asked(Ask::File(name.to_owned()))?))
    }

    fn has_files(&self) -> bool {
        self.has_files
    }

    fn keep(&self, name: &str, contents: Option<&[u8]>) -> Result<(), Failure> {
        let contents = contents.map(<[u8]>::to_vec);
        self.asked(Ask::Keep(name.to_owned(), contents)).map(|_| ())
    }
}

/// The statement that stands for a file in what is watched and recorded.
pub(crate) fn file_statement(name: &str) -> String {
    format!("FILE {name}")
}

/// The same for a file that is kept, or that is not any more.
pub(crate) fn kept_statement(name: &str, kept: bool) -> String {
    format!("{} {name}", if kept { "KEEP" } else { "LEAVE" })
}

/// The contents of a file in the answer that stands for it.
pub(crate) fn contents(rows: &Rows) -> Option<String> {
    match rows.rows.first().map(|row| &**row) {
        Some([Cell::Text(contents)]) => Some(contents.clone()),
        _ => None,
    }
}

/// Base64, as Python's `base64.b64encode`.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let all = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let bits = u32::from(all[0]) << 16 | u32::from(all[1]) << 8 | u32::from(all[2]);
        for at in 0..4 {
            if at <= chunk.len() {
                out.push(char::from(DIGITS[(bits >> (18 - 6 * at) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn refused(message: String) -> Failure {
    Failure {
        state: String::new(),
        message,
    }
}

fn is_plain(name: &str) -> Result<(), Failure> {
    let plain = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric());
    if name.split('/').all(plain) {
        return Ok(());
    }
    Err(refused(format!("{name} is no file of a filestore")))
}

/// Keep a file in the filestore as Odoo does it: its cleaning is told of the name first,
/// in case the transaction does not end well, and a file that is there stays as it is.
fn keep(filestore: Option<&Path>, name: &str, contents: Option<&[u8]>) -> Result<Rows, Failure> {
    let Some(filestore) = filestore else {
        return Err(refused(format!("no filestore is given for {name}")));
    };
    is_plain(name)?;
    let write = |path: &Path, contents: &[u8]| {
        if path.exists() {
            return Ok(());
        }
        let directory = path.parent().unwrap_or(filestore);
        std::fs::create_dir_all(directory)?;
        // Nobody reads half a file, also when two write the same.
        let part = path.with_extension(format!(
            "{}-{:?}",
            std::process::id(),
            thread::current().id()
        ));
        let done = std::fs::write(&part, contents).and_then(|()| std::fs::rename(&part, path));
        if done.is_err() {
            // Nothing else knows of it. What went wrong is said by `done`.
            let _ = std::fs::remove_file(&part);
        }
        done
    };
    let path = filestore.join(name);
    let of = |path: &Path, contents: &[u8]| {
        write(path, contents).map_err(|e| refused(format!("{}: {e}", path.display())))
    };
    if contents.is_none() || !path.exists() {
        of(&filestore.join("checklist").join(name), &[])?;
    }
    if let Some(contents) = contents {
        of(&path, contents)?;
    }
    Ok(Rows::default())
}

/// A file of the filestore as an answer: one row with its contents, or none
/// where there is no filestore. Odoo names a file by two directories below it.
fn file(filestore: Option<&Path>, name: &str) -> Result<Rows, Failure> {
    let Some(filestore) = filestore else {
        return Ok(Rows::default());
    };
    is_plain(name)?;
    let path = filestore.join(name);
    let bytes = std::fs::read(&path).map_err(|e| refused(format!("{}: {e}", path.display())))?;
    Ok(Rows {
        names: Vec::new(),
        rows: vec![vec![Cell::Text(base64(&bytes))]],
    })
}

/// Run `program` with the stack that compiled methods need.
pub fn with_stack<T: Send>(program: impl FnOnce() -> T + Send) -> std::io::Result<T> {
    thread::scope(|scope| {
        let own = thread::Builder::new().stack_size(STACK);
        let running = own.spawn_scoped(scope, program)?;
        let done = running.join();
        Ok(done.unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
    })
}

/// Run `program` on the transaction, while `watch` sees what it asks.
pub(crate) fn serve<T: Send>(
    tx: &mut Transaction<'_>,
    filestore: Option<&Path>,
    program: impl FnOnce(Rc<dyn Database>) -> T + Send,
    mut watch: impl FnMut(&str, &Result<Rows, Failure>),
) -> std::io::Result<T> {
    let has_files = filestore.is_some();
    thread::scope(|scope| {
        let (ask, asked) = channel::<Ask>();
        let (reply, answer) = channel();
        let own = thread::Builder::new().name("odoo".into()).stack_size(STACK);
        let running = own.spawn_scoped(scope, move || {
            let _done = Done(ask.clone());
            program(Rc::new(Remote {
                ask,
                answer,
                has_files,
            }))
        })?;
        for ask in asked {
            let (sql, rows) = match ask {
                Ask::Sql(sql) => {
                    let rows = statement(tx, &sql);
                    (sql, rows)
                }
                Ask::Done => break,
                Ask::File(name) => (file_statement(&name), file(filestore, &name)),
                Ask::Keep(name, contents) => (
                    kept_statement(&name, contents.is_some()),
                    keep(filestore, &name, contents.as_deref()),
                ),
            };
            watch(&sql, &rows);
            // Nobody waits for the answer when the program is gone.
            let _ = reply.send(rows);
        }
        match running.join() {
            Ok(done) => Ok(done),
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}

/// The same for a program that runs here, on a thread with [`STACK`]. Another one has the
/// transaction meanwhile.
pub(crate) fn serve_here<T>(
    tx: &mut Transaction<'_>,
    filestore: Option<&Path>,
    program: impl FnOnce(Rc<dyn Database>) -> T,
) -> std::io::Result<T> {
    let has_files = filestore.is_some();
    thread::scope(|scope| {
        let (ask, asked) = channel::<Ask>();
        let (reply, answer) = channel();
        let own = thread::Builder::new().name("database".into());
        own.spawn_scoped(scope, move || {
            for ask in asked {
                let rows = match ask {
                    Ask::Sql(sql) => statement(tx, &sql),
                    Ask::File(name) => file(filestore, &name),
                    Ask::Keep(name, contents) => keep(filestore, &name, contents.as_deref()),
                    Ask::Done => break,
                };
                let _ = reply.send(rows);
            }
        })?;
        let _done = Done(ask.clone());
        Ok(program(Rc::new(Remote {
            ask,
            answer,
            has_files,
        })))
    })
}

/// What the database says, as psycopg2 shows it: for a constraint with the row.
fn said(db: &postgres::error::DbError) -> String {
    match db.detail() {
        Some(detail) if db.code().code().starts_with("23") => {
            format!("{}\nDETAIL:  {detail}\n", db.message())
        }
        _ => db.message().to_owned(),
    }
}

fn failure(e: &postgres::Error) -> Failure {
    match e.as_db_error() {
        Some(db) => Failure {
            state: db.code().code().to_owned(),
            message: said(db),
        },
        None => Failure {
            state: String::new(),
            message: e
                .source()
                .map_or_else(|| e.to_string(), |s| format!("{e}: {s}")),
        },
    }
}

fn statement(tx: &mut Transaction<'_>, sql: &str) -> Result<Rows, Failure> {
    // In one go: it has no parameters whose types would have to be asked for first.
    let rows = tx.query_typed(sql, &[]).map_err(|e| failure(&e))?;
    let mut out = Rows::default();
    if let Some(first) = rows.first() {
        out.names = first
            .columns()
            .iter()
            .map(|c| c.name().to_owned())
            .collect();
    }
    for row in &rows {
        let cells = (0..row.len()).map(|at| row.try_get::<_, Read>(at).map(|cell| cell.0));
        let cells = cells.collect::<Result<_, _>>().map_err(|e| failure(&e))?;
        out.rows.push(cells);
    }
    Ok(out)
}

struct Read(Cell);

/// `numeric` as a decimal: digits in base 10000, the weight of the first, the
/// sign and how many digits follow the point.
fn numeric(raw: &[u8]) -> Result<f64, Box<dyn Error + Sync + Send>> {
    let word = |at: usize| -> Result<u16, &'static str> {
        let bytes = raw.get(2 * at..2 * at + 2).ok_or("a short numeric")?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    };
    let (count, weight, sign) = (word(0)?, word(1)?.cast_signed(), word(2)?);
    if sign == 0xC000 {
        return Ok(f64::NAN);
    }
    let mut text = String::from(if sign == 0x4000 { "-0" } else { "0" });
    for at in 0..count {
        text.push_str(&format!("{:04}", word(4 + usize::from(at))?));
    }
    // The digits are a whole number, which the exponent puts in its place.
    let exponent = 4 * (i32::from(weight) + 1 - i32::from(count));
    Ok(format!("{text}e{exponent}").parse()?)
}

impl<'a> FromSql<'a> for Read {
    fn from_sql(kind: &Type, raw: &'a [u8]) -> Result<Self, Box<dyn Error + Sync + Send>> {
        if let Kind::Array(_) = kind.kind() {
            let cells = Vec::<Self>::from_sql(kind, raw)?;
            return Ok(Self(Cell::List(cells.into_iter().map(|c| c.0).collect())));
        }
        Ok(Self(match *kind {
            Type::BOOL => Cell::Bool(bool::from_sql(kind, raw)?),
            Type::INT2 => Cell::Int(i16::from_sql(kind, raw)?.into()),
            Type::INT4 => Cell::Int(i32::from_sql(kind, raw)?.into()),
            Type::INT8 => Cell::Int(i64::from_sql(kind, raw)?),
            Type::OID => Cell::Int(u32::from_sql(kind, raw)?.into()),
            Type::FLOAT4 => Cell::Float(f32::from_sql(kind, raw)?.into()),
            Type::FLOAT8 => Cell::Float(f64::from_sql(kind, raw)?),
            Type::NUMERIC => Cell::Float(numeric(raw)?),
            Type::DATE => Cell::Date(NaiveDate::from_sql(kind, raw)?.to_string()),
            Type::JSON | Type::JSONB => Cell::Json(serde_json::Value::from_sql(kind, raw)?),
            Type::VOID => Cell::Null,
            _ if <&str>::accepts(kind) => Cell::Text(<&str>::from_sql(kind, raw)?.to_owned()),
            _ => return Err(format!("a column of type {kind}").into()),
        }))
    }

    fn from_sql_null(_: &Type) -> Result<Self, Box<dyn Error + Sync + Send>> {
        Ok(Self(Cell::Null))
    }

    fn accepts(_: &Type) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{base64, contents, file, keep, numeric};

    #[test]
    fn a_file_is_kept_as_odoo_does_it() {
        let store = std::env::temp_dir().join(format!("od-keep-{}", std::process::id()));
        std::fs::create_dir_all(&store).unwrap();
        let (list, at) = (store.join("checklist/ab/abc"), store.join("ab/abc"));
        keep(Some(&store), "ab/abc", Some(b"new")).unwrap();
        assert_eq!(std::fs::read(&at).unwrap(), b"new");
        assert!(
            list.exists(),
            "Odoo's cleaning looks at what is not committed"
        );
        // What has the name has the contents: it is not written again.
        std::fs::remove_file(&list).unwrap();
        keep(Some(&store), "ab/abc", Some(b"other")).unwrap();
        assert_eq!(std::fs::read(&at).unwrap(), b"new");
        assert!(!list.exists());
        // One that is not needed is only told.
        keep(Some(&store), "ab/abc", None).unwrap();
        assert!(at.exists() && list.exists());
        for outside in ["../abc", "/etc/abc", "ab/../../abc"] {
            assert!(keep(Some(&store), outside, Some(b"")).is_err(), "{outside}");
        }
        assert!(keep(None, "ab/abc", Some(b"")).is_err());
        std::fs::remove_dir_all(&store).unwrap();
    }

    /// As `numeric_send` writes them.
    #[test]
    fn a_numeric_is_read_to_its_last_digit() {
        let raw =
            |words: &[u16]| -> Vec<u8> { words.iter().flat_map(|w| w.to_be_bytes()).collect() };
        for (words, value) in [
            (&[0, 0, 0, 2][..], 0.0),
            (&[2, 0, 0, 2, 12, 3400], 12.34),
            (&[1, 0xFFFF, 0x4000, 4, 5], -0.0005),
            (&[2, 1, 0, 0, 12, 3456], 123_456.0),
            (&[1, 2, 0, 0, 7], 700_000_000.0),
        ] {
            assert_eq!(numeric(&raw(words)).unwrap().to_bits(), f64::to_bits(value));
        }
        assert!(numeric(&raw(&[0, 0, 0xC000, 0])).unwrap().is_nan());
        assert!(numeric(&raw(&[2, 0, 0, 2, 12])).is_err());
    }

    /// As Python's `base64.b64encode`.
    #[test]
    fn contents_are_in_base64() {
        for (bytes, text) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
        ] {
            assert_eq!(base64(bytes.as_bytes()), text);
        }
        assert_eq!(base64(&[0xfb, 0xff, 0xfe]), "+//+");
    }

    #[test]
    fn a_file_is_one_of_the_filestore_or_none() {
        let here = std::env::temp_dir().join(format!("od-filestore-{}", std::process::id()));
        std::fs::create_dir_all(here.join("ab")).unwrap();
        std::fs::write(here.join("ab/abcd"), b"hi").unwrap();
        let found = file(Some(&here), "ab/abcd").unwrap();
        assert_eq!(contents(&found).as_deref(), Some("aGk="));
        // No filestore: nothing, which the store refuses by name.
        assert_eq!(contents(&file(None, "ab/abcd").unwrap()), None);
        // A name that leaves the filestore, and a file that is not there.
        for name in ["../ab/abcd", "/etc/passwd", "ab//abcd", "ab/none"] {
            assert!(file(Some(&here), name).is_err(), "{name}");
        }
        std::fs::remove_dir_all(&here).unwrap();
    }
}
