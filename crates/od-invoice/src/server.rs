//! The transaction behind the records. Compiled code cannot borrow it, so it
//! runs in a thread of its own and asks for every statement.

use std::error::Error;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

use chrono::NaiveDate;
use od_orm::database::{Cell, Database, Failure, Rows};
use postgres::types::{FromSql, Kind, Type};
use postgres::Transaction;

/// Methods call each other deeply, and a debug build needs much for each.
const STACK: usize = 512 << 20;

struct Remote {
    ask: Sender<String>,
    answer: Receiver<Result<Rows, Failure>>,
}

impl Database for Remote {
    fn query(&self, sql: &str) -> Result<Rows, Failure> {
        let gone = |what: String| Failure {
            state: String::new(),
            message: what,
        };
        self.ask
            .send(sql.to_owned())
            .map_err(|e| gone(e.to_string()))?;
        self.answer.recv().map_err(|e| gone(e.to_string()))?
    }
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
    program: impl FnOnce(Rc<dyn Database>) -> T + Send,
    mut watch: impl FnMut(&str, &Result<Rows, Failure>),
) -> std::io::Result<T> {
    thread::scope(|scope| {
        let (ask, asked) = channel::<String>();
        let (reply, answer) = channel();
        let own = thread::Builder::new().name("odoo".into()).stack_size(STACK);
        let running = own.spawn_scoped(scope, move || program(Rc::new(Remote { ask, answer })))?;
        // It ends when the program drops its side.
        for sql in asked {
            // Nobody waits for the answer when the program is gone.
            let rows = statement(tx, &sql);
            watch(&sql, &rows);
            let _ = reply.send(rows);
        }
        match running.join() {
            Ok(done) => Ok(done),
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}

fn failure(e: &postgres::Error) -> Failure {
    match e.as_db_error() {
        Some(db) => Failure {
            state: db.code().code().to_owned(),
            message: db.message().to_owned(),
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
    let rows = tx.query(sql, &[]).map_err(|e| failure(&e))?;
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
    use super::numeric;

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
}
