//! The database behind a store: what it is asked, and how a value is written
//! into SQL and read back, as `psycopg2` does both.

use std::fmt;

use ruff_python_polyfill::{format, iter, Date, Dict, Exc, Value, R};

/// What a column of a row holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    /// As `2024-01-31`.
    Date(String),
    Json(serde_json::Value),
    List(Vec<Self>),
}

/// The names of the columns, and the rows.
#[derive(Debug, Clone, Default)]
pub struct Rows {
    pub names: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
}

/// Why the database did not answer.
#[derive(Debug, Clone)]
pub struct Failure {
    /// `SQLSTATE`, or nothing when the database was not reached.
    pub state: String,
    pub message: String,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

/// A cell where a nearer tier has it, whose text is not a copy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Near<'a> {
    Null,
    Bool(bool),
    Int(i64),
    /// Any other number, as PostgreSQL prints it.
    Number(&'a str),
    /// Of a date as `2024-01-31`.
    Text(&'a str),
    /// As `2024-01-31 10:00:00`.
    Time(&'a str),
    Json(&'a str),
}

impl Near<'_> {
    /// The cell as `row_to_json` has it. `None`: this is no JSON.
    #[must_use]
    pub fn json(self) -> Option<serde_json::Value> {
        use serde_json::Value as Json;
        Some(match self {
            Self::Null => Json::Null,
            Self::Bool(b) => Json::Bool(b),
            Self::Int(i) => Json::from(i),
            // `NaN` and the infinities are strings there.
            Self::Number(text) => {
                serde_json::from_str(text).unwrap_or_else(|_| Json::String(text.to_owned()))
            }
            Self::Text(text) => Json::String(text.to_owned()),
            Self::Time(text) => Json::String(text.replacen(' ', "T", 1)),
            Self::Json(text) => serde_json::from_str(text).ok()?,
        })
    }
}

/// The table of a many2many, from one of its sides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Links<'a> {
    pub relation: &'a str,
    /// The column of the records that have the list, and that of those in it.
    pub one: &'a str,
    pub other: &'a str,
    /// The table of those in it.
    pub to: &'a str,
    /// The columns of that table that they are in the order of, and whether each descends.
    /// Then their ids decide.
    pub order: &'a [(&'a str, bool)],
}

impl Links<'_> {
    /// The list of the record `of`, as an array in JSON.
    #[must_use]
    pub fn sql(&self, of: &str) -> String {
        let Links {
            relation,
            one,
            other,
            to,
            order,
        } = self;
        let order: Vec<String> = order
            .iter()
            .map(|(by, down)| format!("x.\"{by}\"{}", if *down { " DESC" } else { "" }))
            .chain(["x.id".to_owned()])
            .collect();
        format!(
            "(SELECT COALESCE(json_agg(x.id ORDER BY {}), '[]') FROM {relation} r JOIN {to} x ON x.id = r.{other} WHERE r.{one} = {of})",
            order.join(", ")
        )
    }
}

/// One transaction of a database.
pub trait Database {
    /// Run one statement, which has no parameters left.
    fn query(&self, sql: &str) -> Result<Rows, Failure>;

    /// Run a statement that writes these rows of a table and nothing else.
    fn write(&self, _table: &str, _ids: &[i64], sql: &str) -> Result<Rows, Failure> {
        self.query(sql)
    }

    /// The ids of these that there are, in their order, from a tier that is nearer than
    /// the database. `read` is given their cells where they are, column by column, each
    /// with the place of its column among `columns`. `None`: ask the database, and forget
    /// what was given.
    fn near_rows(
        &self,
        _table: &str,
        _ids: &[i64],
        _columns: &[&str],
        _read: &mut dyn FnMut(usize, Near<'_>),
    ) -> Result<Option<Vec<i64>>, Failure> {
        Ok(None)
    }

    /// The ids of the rows whose `column` is `owner`, in their order, likewise.
    fn near_ids(
        &self,
        _table: &str,
        _column: &str,
        _owner: i64,
    ) -> Result<Option<Vec<i64>>, Failure> {
        Ok(None)
    }

    /// For each of these ids what a table of pairs leads to, in the order that is asked
    /// for, likewise.
    fn near_links(&self, _of: &Links<'_>, _ids: &[i64]) -> Result<Option<Vec<Vec<i64>>>, Failure> {
        Ok(None)
    }

    /// Odoo forgets what it keeps, in this session at once. Its other processes are told
    /// with the changes ([`Store::commit`](crate::Store::commit)).
    fn forgets(&self) {}

    /// The contents of a file of Odoo's filestore by the name that an
    /// attachment has for it, in base64 as Odoo gives them. `None` where no
    /// filestore is known.
    fn file(&self, _name: &str) -> Result<Option<String>, Failure> {
        Ok(None)
    }

    /// Whether Odoo's filestore is known.
    fn has_files(&self) -> bool {
        false
    }

    /// Put a file with these contents into Odoo's filestore. `None` says that nothing
    /// has it any more, and Odoo's cleaning takes it away unless something has it again.
    /// A file does not go when the transaction is taken back: Odoo's cleaning is told of
    /// a new one too.
    fn keep(&self, name: &str, _contents: Option<&[u8]>) -> Result<(), Failure> {
        Err(Failure {
            state: String::new(),
            message: format!("no filestore is given for {name}"),
        })
    }
}

impl From<Failure> for Exc {
    fn from(failure: Failure) -> Self {
        let kind = match failure.state.as_str() {
            "23505" => "psycopg2.errors.UniqueViolation",
            "23503" => "psycopg2.errors.ForeignKeyViolation",
            "23502" => "psycopg2.errors.NotNullViolation",
            "23514" => "psycopg2.errors.CheckViolation",
            "23P01" => "psycopg2.errors.ExclusionViolation",
            "40001" => "psycopg2.errors.SerializationFailure",
            "40P01" => "psycopg2.errors.DeadlockDetected",
            _ => "psycopg2.DatabaseError",
        };
        Self::new(kind, failure.message)
    }
}

/// JSON as a Python value.
pub fn decode_json(value: &serde_json::Value) -> Value {
    use serde_json::Value as Json;
    match value {
        Json::Null => Value::None,
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => n
            .as_i64()
            .map_or_else(|| Value::Float(n.as_f64().unwrap_or(f64::NAN)), Value::Int),
        Json::String(s) => Value::str(s.as_str()),
        Json::Array(items) => Value::list(items.iter().map(decode_json).collect()),
        Json::Object(items) => {
            let mut dict = Dict::default();
            for (key, value) in items {
                // A string can always be a key.
                let _ = dict.insert(Value::str(key.as_str()), decode_json(value));
            }
            Value::dict(dict)
        }
    }
}

impl Cell {
    pub fn value(&self) -> R {
        Ok(match self {
            Self::Null => Value::None,
            Self::Bool(b) => Value::Bool(*b),
            Self::Int(i) => Value::Int(*i),
            Self::Float(x) => Value::Float(*x),
            Self::Text(s) => Value::str(s.as_str()),
            Self::Date(s) => Value::Date(Date::parse(s)?),
            Self::Json(json) => decode_json(json),
            Self::List(cells) => Value::list(cells.iter().map(Self::value).collect::<R<Vec<_>>>()?),
        })
    }
}

/// A string as SQL has it.
pub fn quoted(text: &str) -> R<String> {
    if text.contains('\0') {
        let what = "A string literal cannot contain NUL (0x00) characters.";
        return Err(Exc::new("ValueError", what));
    }
    Ok(format!("'{}'", text.replace('\'', "''")))
}

/// A value as `psycopg2` writes it into a statement.
pub fn literal(value: &Value) -> R<String> {
    let all =
        |value: &Value| -> R<Vec<String>> { iter(value)?.collect()?.iter().map(literal).collect() };
    Ok(match value {
        Value::None => "NULL".into(),
        Value::Bool(b) => b.to_string(),
        // `a -%s` is no comment.
        Value::Int(i) if *i < 0 => format!(" {i}"),
        Value::Int(i) => i.to_string(),
        Value::Float(x) if x.is_finite() => {
            let text = format::float_repr(*x);
            if x.is_sign_negative() {
                format!(" {text}")
            } else {
                text
            }
        }
        Value::Str(s) | Value::Markup(s) => quoted(s)?,
        Value::Date(d) => format!("'{d}'::date"),
        Value::DateTime(d) => format!("'{d}'::timestamp"),
        Value::List(_) => match all(value)?.as_slice() {
            [] => "'{}'".into(),
            items => format!("ARRAY[{}]", items.join(", ")),
        },
        Value::Tuple(_) => match all(value)?.as_slice() {
            // Odoo writes an empty tuple as one with NULL.
            [] => "(NULL)".into(),
            items => format!("({})", items.join(", ")),
        },
        // What psycopg says of an object that it knows no way to write.
        Value::Instance(of) => {
            let kind = of.class.name.rsplit('.').next().unwrap_or_default();
            let what = format!("can't adapt type '{kind}'");
            return Err(Exc::new("psycopg2.ProgrammingError", what));
        }
        other => {
            return Err(Exc::not_lowered(format!(
                "a '{}' in SQL",
                other.type_name()
            )))
        }
    })
}

/// `code % parameters`: each `%s` or `%(name)s` is replaced by its value.
/// Without parameters nothing is.
pub fn bound(code: &str, parameters: &Value) -> R<String> {
    if matches!(parameters, Value::None) {
        return Ok(code.to_owned());
    }
    let named = matches!(parameters, Value::Dict(_) | Value::FrozenDict(_));
    let mut given = if named {
        Vec::new()
    } else {
        iter(parameters)?.collect()?
    }
    .into_iter();
    let (mut out, mut rest) = (String::with_capacity(code.len()), code);
    while let Some((before, after)) = rest.split_once('%') {
        out.push_str(before);
        if let Some(after) = after.strip_prefix('%') {
            out.push('%');
            rest = after;
        } else if let (false, Some(after)) = (named, after.strip_prefix('s')) {
            let value = given.next();
            let value = value.ok_or_else(|| Exc::new("IndexError", "tuple index out of range"))?;
            out.push_str(&literal(&value)?);
            rest = after;
        } else if let (true, Some((name, after))) = (
            named,
            after.strip_prefix('(').and_then(|a| a.split_once(")s")),
        ) {
            let value = parameters.with_dict(|d| d.get(&Value::str(name)).cloned());
            let value = value.ok_or_else(|| Exc::new("KeyError", format!("'{name}'")))?;
            out.push_str(&literal(&value)?);
            rest = after;
        } else {
            return Err(Exc::not_lowered(format!("the format of the query {code}")));
        }
    }
    out.push_str(rest);
    if given.next().is_some() {
        let what = "not all arguments converted during string formatting";
        return Err(Exc::type_error(what));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_statement_gets_its_values() {
        let values = Value::list(vec![
            Value::Int(-3),
            Value::str("O'Neill %s"),
            Value::list(vec![Value::Int(1), Value::Int(2)]),
            Value::tuple(vec![Value::Float(0.1), Value::None]),
            Value::list(Vec::new()),
        ]);
        let sql = bound("a -%s, %s, %s, %s, %s, 5 %% 2", &values).unwrap();
        assert_eq!(
            sql,
            "a - -3, 'O''Neill %s', ARRAY[1, 2], (0.1, NULL), '{}', 5 % 2"
        );
        let mut named = Dict::default();
        named.insert(Value::str("x"), Value::Bool(true)).unwrap();
        let named = Value::dict(named);
        assert_eq!(bound("%(x)s or %(x)s", &named).unwrap(), "true or true");
        assert_eq!(bound("a LIKE '%s'", &Value::None).unwrap(), "a LIKE '%s'");
        for (code, parameters) in [
            ("%s", Value::list(Vec::new())),
            ("", Value::list(vec![Value::None])),
            ("%(y)s", named),
            ("%d", Value::list(vec![Value::None])),
            ("%s", Value::list(vec![Value::str("a\0")])),
            ("%s", Value::list(vec![Value::Float(f64::NAN)])),
        ] {
            assert!(bound(code, &parameters).is_err(), "{code}");
        }
    }
}
