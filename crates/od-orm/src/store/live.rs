//! A store in front of a database: a record is fetched when it is read, a new
//! one is inserted when it is created, what changed is written before anybody
//! asks the database, and a search is one of the database.
//!
//! The store and the database are in one transaction. Nothing here commits it,
//! and after an error it is of no more use, as in Odoo.

use std::cell::{Cell as Flag, OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt::Write;
use std::rc::Rc;

use ruff_python_polyfill::{ops, Args, Ctx, Date, DateTime, Dict, Env, Exc, Records, Value, R};
use serde_json::{json, Map, Value as Json};

use super::{plain, single, Held, Place, Row, Slot, State, Store};
use crate::columns::{Record, Table, Tables, Values};
use crate::database::{bound, decode_json, quoted, Cell, Database, Links, Near, Rows};
use crate::registry::{Dependent, Field};

/// Kinds of fields that no compiled rule reads. One that does is an error.
const NOT_READ: &[&str] = &["properties", "binary"];
/// What the database is told of every row besides.
pub(super) const LOG: &[&str] = &["create_uid", "create_date", "write_uid", "write_date"];

/// Whose defaults a field that each company has its own of falls back to.
const SUPERUSER: i64 = 1;

/// By model, record and field. `None` is NULL.
type Kept = Tables<(), Option<Value>>;

/// The type of each column of a table.
type Types = BTreeMap<String, String>;

/// Defaults as JSON, by model and field.
type Defaults = BTreeMap<(String, String), Json>;

/// Of each record those that were found with it.
type Beside = HashMap<i64, Rc<[i64]>>;

pub(super) struct Live {
    database: RefCell<Rc<dyn Database>>,
    /// The table of each model that the registry has.
    models: BTreeMap<String, String>,
    /// Whether `cr.commit()` was called: a rollback goes back to that.
    pub(super) kept_some: Flag<bool>,
    /// How many savepoints of `cr.savepoint()` are open.
    pub(super) savepoints: Flag<usize>,
    /// By table, the type of each column.
    columns: OnceCell<BTreeMap<String, Types>>,
    /// What the database has of each record, as far as it was read.
    kept: RefCell<Kept>,
    /// Of which owners all lines are loaded: their model, the field that leads
    /// to the owner, and the owner.
    whole: RefCell<HashSet<Place>>,
    /// The lists that were read, by the record that has them.
    seen: RefCell<HashSet<Place>>,
    /// The lines of a list that who read it first may not read, and nobody sees then.
    hidden: RefCell<BTreeMap<(String, i64, String), Vec<i64>>>,
    /// By model, the records that were found with each: Odoo reads them together
    /// when it reads one.
    beside: RefCell<HashMap<String, Beside>>,
    /// Records that came along with another one, and that nobody read yet: whether
    /// the user may is still to be asked.
    unasked: RefCell<HashSet<(String, i64)>>,
    /// What was read again at once because somebody told the store to forget it, by model:
    /// the records and the fields. Odoo reads that when it is asked for, which may be
    /// after a statement of its own has changed the rows.
    anew: RefCell<Vec<Anew>>,
    /// Records that may differ from their row.
    touched: RefCell<BTreeSet<(String, i64)>>,
    /// Records that `write` was called on, and the user who called it: Odoo
    /// writes who wrote them and when, also when nothing else changes.
    written: RefCell<BTreeMap<(String, i64), i64>>,
    /// By model, the records that a change led back to through a list on the other side,
    /// and by which field: Odoo knows nothing else of them until somebody reads more.
    led: RefCell<BTreeMap<String, BTreeMap<i64, String>>>,
    /// What is read now is what a statement of Odoo's would look at.
    asking: Flag<bool>,
    /// Records of which a column got another value: Odoo writes them, also when it
    /// has the first one again by then.
    changed: RefCell<HashSet<(String, i64)>>,
    /// The defaults that somebody set, by company and user.
    defaults: RefCell<BTreeMap<(i64, i64), Rc<Defaults>>>,
    /// What the last statement of `env.cr` returned.
    pub(super) fetched: RefCell<(Vec<String>, VecDeque<Vec<Cell>>)>,
    /// What depends on a change in a way that only a search can follow, and the
    /// record that changed.
    later: RefCell<Vec<((Dependent, i64), Held)>>,
    /// How much was due when each of these searches first came to wait.
    asked: RefCell<Vec<((Dependent, i64), u64)>>,
    /// How many records are being made that the database does not have yet.
    unfinished: std::cell::Cell<usize>,
    /// An error where nobody could be told.
    failed: RefCell<Option<Exc>>,
}

type Anew = (String, Vec<i64>, Vec<Rc<str>>);

/// Counts records that are being made, until it is dropped.
pub(super) struct Making<'a>(&'a std::cell::Cell<usize>);

impl Drop for Making<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get().saturating_sub(1));
    }
}

/// What is read is read by a statement, until it is dropped.
pub(super) struct Asking<'a>(&'a Flag<bool>, bool);

impl Drop for Asking<'_> {
    fn drop(&mut self) {
        self.0.set(self.1);
    }
}

impl Live {
    /// Whether the store has of a record what the database has: it was read or inserted.
    pub(super) fn has(&self, model: &str, id: i64) -> bool {
        let kept = self.kept.borrow();
        kept.get(model).is_some_and(|kept| kept.get(id).is_some())
    }

    pub(super) fn new(database: Rc<dyn Database>, models: BTreeMap<String, String>) -> Self {
        Self {
            database: RefCell::new(database),
            models,
            kept_some: Flag::new(false),
            savepoints: Flag::new(0),
            columns: OnceCell::new(),
            kept: RefCell::default(),
            whole: RefCell::default(),
            seen: RefCell::default(),
            hidden: RefCell::default(),
            beside: RefCell::default(),
            unasked: RefCell::default(),
            anew: RefCell::default(),
            touched: RefCell::default(),
            written: RefCell::default(),
            led: RefCell::default(),
            asking: Flag::new(false),
            changed: RefCell::default(),
            defaults: RefCell::default(),
            fetched: RefCell::default(),
            later: RefCell::default(),
            asked: RefCell::default(),
            unfinished: std::cell::Cell::default(),
            failed: RefCell::default(),
        }
    }

    pub(super) fn database(&self) -> Rc<dyn Database> {
        Rc::clone(&self.database.borrow())
    }

    /// Know nothing but what the tables look like, and ask this database.
    pub(super) fn begin(&self, database: Rc<dyn Database>) {
        // Every field, so that none is forgotten that is of one session.
        let Self {
            database: asked_now,
            models: _,
            columns: _,
            kept_some,
            savepoints,
            kept,
            whole,
            seen,
            hidden,
            beside,
            unasked,
            anew,
            touched,
            written,
            led,
            asking,
            changed,
            defaults,
            fetched,
            later,
            asked,
            unfinished,
            failed,
        } = self;
        *asked_now.borrow_mut() = database;
        kept_some.set(false);
        savepoints.set(0);
        kept.take();
        whole.take();
        seen.take();
        hidden.take();
        beside.take();
        unasked.take();
        anew.take();
        touched.take();
        written.take();
        led.take();
        asking.set(false);
        changed.take();
        defaults.take();
        fetched.take();
        later.take();
        asked.take();
        unfinished.set(0);
        failed.take();
    }

    pub(super) fn run(&self, sql: &str) -> R<Rows> {
        if let Some(failed) = self.failed.borrow().clone() {
            return Err(failed);
        }
        let rows = self.database().query(sql)?;
        if let Some(table) = finds_records(sql) {
            let ids = rows.rows.iter().map(|row| match &**row {
                [Cell::Int(id)] => Some(*id),
                _ => None,
            });
            if let Some(ids) = ids.collect::<Option<Vec<_>>>() {
                let of = self.models.iter().filter(|(_, known)| *known == table);
                of.for_each(|(model, _)| self.together(model, &ids));
            }
        }
        Ok(rows)
    }

    /// Say that these records of a model were found together.
    fn together(&self, model: &str, ids: &[i64]) {
        if ids.len() < 2 {
            return;
        }
        let all: Rc<[i64]> = ids.into();
        let mut beside = self.beside.borrow_mut();
        let of = beside.entry(model.to_owned()).or_default();
        of.extend(ids.iter().map(|id| (*id, Rc::clone(&all))));
    }

    /// Say that each of these is on its own, whatever it was found with.
    pub(super) fn apart(&self, model: &str, ids: &[i64]) {
        if let Some(of) = self.beside.borrow_mut().get_mut(model) {
            of.retain(|id, _| !ids.contains(id));
        }
    }

    /// Whether a record only came along with another one so far.
    pub(super) fn came_along(&self, model: &str, id: i64) -> bool {
        let unasked = self.unasked.borrow();
        !unasked.is_empty() && unasked.contains(&(model.to_owned(), id))
    }

    /// This record and those found with it that came along as it did.
    pub(super) fn unasked_with(&self, model: &str, id: i64) -> Vec<i64> {
        let beside = self.beside.borrow();
        let all = beside.get(model).and_then(|of| of.get(&id));
        let others = all.into_iter().flat_map(|all| all.iter().copied());
        let others = others.filter(|other| *other != id && self.came_along(model, *other));
        std::iter::once(id).chain(others).collect()
    }

    /// Somebody who is no superuser reads one of these, and may. That a superuser
    /// reads one says nothing: asking whether somebody may does that too.
    pub(super) fn may_be_read(&self, model: &str, ids: &[i64]) {
        let mut unasked = self.unasked.borrow_mut();
        for id in ids {
            unasked.remove(&(model.to_owned(), *id));
        }
    }

    /// One record and those that were found with it, as far as nobody read them.
    fn with_others(&self, model: &str, id: i64) -> Vec<i64> {
        let beside = self.beside.borrow();
        let all = beside.get(model).and_then(|of| of.get(&id));
        let kept = self.kept.borrow();
        let kept = kept.get(model);
        let is_new = |other: &&i64| {
            **other > 0 && **other != id && !kept.is_some_and(|kept| kept.contains(**other))
        };
        let all = all.into_iter().flat_map(|all| {
            // Those that come after it first.
            let at = all.iter().position(|other| *other == id).unwrap_or(0);
            all[at..].iter().chain(&all[..at])
        });
        let others = all.filter(is_new).copied().take(AT_ONCE - 1);
        std::iter::once(id).chain(others).collect()
    }

    /// Run a statement that writes one row of a table.
    fn write(&self, table: &str, id: i64, sql: &str) -> R<Rows> {
        if let Some(failed) = self.failed.borrow().clone() {
            return Err(failed);
        }
        Ok(self.database().write(table, &[id], sql)?)
    }

    /// As [`Database::near_rows`], until `read` fails.
    fn near_rows(
        &self,
        table: &str,
        ids: &[i64],
        columns: &[&str],
        mut read: impl FnMut(usize, Near<'_>) -> R<()>,
    ) -> R<Option<Vec<i64>>> {
        if let Some(failed) = self.failed.borrow().clone() {
            return Err(failed);
        }
        let mut said = Ok(());
        let mut read = |column: usize, cell: Near<'_>| {
            if said.is_ok() {
                said = read(column, cell);
            }
        };
        let there = self.database().near_rows(table, ids, columns, &mut read)?;
        match there {
            Some(there) => said.map(|()| Some(there)),
            None => Ok(None),
        }
    }

    fn near_ids(&self, table: &str, column: &str, owner: i64) -> R<Option<Vec<i64>>> {
        if let Some(failed) = self.failed.borrow().clone() {
            return Err(failed);
        }
        Ok(self.database().near_ids(table, column, owner)?)
    }

    fn near_links(&self, of: &Links<'_>, ids: &[i64]) -> R<Option<Vec<Vec<i64>>>> {
        if let Some(failed) = self.failed.borrow().clone() {
            return Err(failed);
        }
        Ok(self.database().near_links(of, ids)?)
    }

    /// What a column that keeps an object has of a record, from the nearer tier. `None`:
    /// ask the database.
    fn near_object(&self, table: &str, id: i64, column: &str) -> R<Option<Json>> {
        let mut found = Json::Null;
        let there = self.near_rows(table, &[id], &[column], |_, cell| {
            let what = || Exc::not_lowered(format!("{cell:?} in {table}.{column}"));
            found = cell.json().ok_or_else(what)?;
            Ok(())
        })?;
        Ok(there.map(|_| found))
    }

    /// A file of Odoo's filestore, as [`Database::file`] gives it.
    pub(super) fn file(&self, name: &str) -> R<Option<String>> {
        if let Some(failed) = self.failed.borrow().clone() {
            return Err(failed);
        }
        Ok(self.database().file(name)?)
    }

    pub(super) fn has_files(&self) -> R<bool> {
        Ok(self.database().has_files())
    }

    /// Put a file into Odoo's filestore, as [`Database::keep`] does it.
    pub(super) fn keep(&self, name: &str, contents: Option<&[u8]>) -> R<()> {
        if let Some(failed) = self.failed.borrow().clone() {
            return Err(failed);
        }
        Ok(self.database().keep(name, contents)?)
    }

    /// What ends or takes back a part of the transaction, which an error does
    /// not stand against.
    pub(super) fn control(&self, sql: &str) -> R<()> {
        self.database().query(sql)?;
        Ok(())
    }

    /// Whether the store has every record of `model` whose `name` is `owner`.
    pub(super) fn is_whole(&self, model: &str, name: &str, owner: i64) -> bool {
        let place = (model.to_owned(), owner, name.to_owned());
        self.whole.borrow().contains(&place)
    }

    /// Say that a list is read, and answer whether it was before.
    pub(super) fn see(&self, model: &str, id: i64, list: &str) -> bool {
        let place = (model.to_owned(), id, list.to_owned());
        !self.seen.borrow_mut().insert(place)
    }

    /// Take back that a list was read: what [`Self::see`] noted of it.
    pub(super) fn unsee(&self, model: &str, id: i64, list: &str) {
        let place = (model.to_owned(), id, list.to_owned());
        self.seen.borrow_mut().remove(&place);
        self.hidden.borrow_mut().remove(&place);
    }

    /// Of a list, what who read it first may not read.
    pub(super) fn hide(&self, model: &str, id: i64, list: &str, lines: Vec<i64>) {
        let place = (model.to_owned(), id, list.to_owned());
        self.hidden.borrow_mut().insert(place, lines);
    }

    pub(super) fn hides(&self, model: &str, id: i64, list: &str) -> Vec<i64> {
        let hidden = self.hidden.borrow();
        if hidden.is_empty() {
            return Vec::new();
        }
        let place = (model.to_owned(), id, list.to_owned());
        hidden.get(&place).cloned().unwrap_or_default()
    }

    /// Whether there is a search to do for what is due.
    pub(super) fn has_later(&self) -> bool {
        !self.later.borrow().is_empty()
    }

    /// Forget everything, also what was not written, and what went wrong with it.
    pub(super) fn forget(&self) {
        self.failed.borrow_mut().take();
        self.kept.borrow_mut().clear();
        self.whole.borrow_mut().clear();
        self.beside.borrow_mut().clear();
        self.unasked.borrow_mut().clear();
        self.anew.borrow_mut().clear();
        self.seen.borrow_mut().clear();
        self.hidden.borrow_mut().clear();
        self.touched.borrow_mut().clear();
        self.written.borrow_mut().clear();
        self.led.borrow_mut().clear();
        self.changed.borrow_mut().clear();
        self.later.borrow_mut().clear();
        self.asked.borrow_mut().clear();
    }

    /// While the answer lives, there are records that are only half made.
    pub(super) fn making(&self) -> Making<'_> {
        self.unfinished.set(self.unfinished.get() + 1);
        Making(&self.unfinished)
    }

    /// `write` was called on a record by a user.
    pub(super) fn wrote(&self, model: &str, id: i64, user: i64) {
        if id > 0 {
            self.touch(model, id);
            self.written
                .borrow_mut()
                .insert((model.to_owned(), id), user);
        }
    }

    /// A column of a record got another value.
    pub(super) fn changed(&self, model: &str, id: i64) {
        if id > 0 {
            self.changed.borrow_mut().insert((model.to_owned(), id));
        }
    }

    /// These are known only by this field so far, or by none.
    fn lead_to(&self, model: &str, by: &str, ids: &[i64]) {
        if !ids.is_empty() {
            let mut led = self.led.borrow_mut();
            let led = led.entry(model.to_owned()).or_default();
            led.extend(ids.iter().map(|id| (*id, by.to_owned())));
        }
    }

    /// A field of a record is read. Odoo then fetches all fields of it and of those that
    /// were found with it, unless that is the one that is known.
    pub(super) fn is_read(&self, model: &str, id: i64, name: &str) {
        let mut led = self.led.borrow_mut();
        if !led.is_empty() && !self.asking.get() {
            let by = led.get(model).and_then(|led| led.get(&id));
            if by.is_some_and(|by| by != name) {
                led.remove(model);
            }
        }
    }

    /// While the answer lives, what is read stands for a statement of Odoo's, which reads
    /// nothing for anybody.
    pub(super) fn asking(&self) -> Asking<'_> {
        Asking(&self.asking, self.asking.replace(true))
    }

    /// Whether Odoo has no value of this field of a record, though one is here.
    pub(super) fn is_led_to(&self, model: &str, id: i64) -> bool {
        let led = self.led.borrow();
        led.get(model).is_some_and(|led| led.contains_key(&id))
    }

    pub(super) fn touch(&self, model: &str, id: i64) {
        if id > 0 {
            self.touched.borrow_mut().insert((model.to_owned(), id));
        }
    }

    /// The columns of a model's table, `None` when it has none.
    pub(super) fn columns(&self, model: &str) -> R<Option<&Types>> {
        if self.columns.get().is_none() {
            let tables: Vec<String> = self
                .models
                .values()
                .map(|table| format!("'{table}'"))
                .collect();
            let rows = self.run(&format!(
                "SELECT c.relname::text, a.attname::text, t.typname::text
                   FROM pg_class c JOIN pg_attribute a ON a.attrelid = c.oid JOIN pg_type t ON t.oid = a.atttypid
                  WHERE c.relnamespace = current_schema::regnamespace AND c.relkind IN ('r', 'v', 'm', 'f', 'p')
                    AND a.attnum > 0 AND NOT a.attisdropped AND c.relname IN ({})",
                tables.join(", ")
            ))?;
            let mut tables: BTreeMap<String, Types> = BTreeMap::new();
            for row in rows.rows {
                let [Cell::Text(table), Cell::Text(column), Cell::Text(kind)] = &*row else {
                    return Err(Exc::type_error("a column of the database"));
                };
                let table = tables.entry(table.clone()).or_default();
                table.insert(column.clone(), kind.clone());
            }
            let _ = self.columns.set(tables);
        }
        let table = self.models.get(model);
        Ok(self
            .columns
            .get()
            .and_then(|known| known.get(table?.as_str())))
    }
}

/// How many records Odoo reads at once.
const AT_ONCE: usize = 1000;

/// The table of a search for records as Odoo writes it, `SELECT "t"."id" FROM "t"`
/// and what follows.
fn finds_records(sql: &str) -> Option<&str> {
    let (table, rest) = sql
        .trim_start()
        .strip_prefix("SELECT \"")?
        .split_once('"')?;
    let rest = rest.strip_prefix(".\"id\" FROM \"")?.strip_prefix(table)?;
    rest.starts_with('"').then_some(table)
}

/// Whether a many2many field has a domain that is asked for when it is read. One
/// that is a text is for the form only.
fn has_domain(field: &Field) -> bool {
    field.relation.is_some() && field.own.get("domain").is_some_and(Json::is_array)
}

fn list(ids: &[i64]) -> String {
    let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
    format!("'{{{}}}'::int[]", ids.join(","))
}

fn ids_of(rows: Rows) -> R<Vec<i64>> {
    let id = |row: &Vec<Cell>| match row.first() {
        Some(Cell::Int(id)) => Ok(*id),
        other => Err(Exc::type_error(format!("the id {other:?}"))),
    };
    rows.rows.iter().map(id).collect()
}

/// NULL is only the same as NULL.
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.type_name() == b.type_name() && a.py_eq(b),
        (a, b) => a.is_none() && b.is_none(),
    }
}

/// A column's value as Odoo keeps it, `None` for NULL.
fn decode(field: &Field, value: &Json) -> R<Option<Value>> {
    if value.is_null() {
        return Ok(None);
    }
    let env = || Rc::new(Env::default());
    let refused = || Exc::not_lowered(format!("{value} in the {} {}", field.kind, field.name));
    Ok(Some(match (field.kind.as_str(), value) {
        ("many2one", id) => {
            let id = id.as_i64().filter(|id| *id != 0);
            Value::records(&field.comodel, id.into_iter().collect(), env())
        }
        ("many2many", Json::Array(ids)) => {
            let ids = ids.iter().map(|id| id.as_i64().ok_or_else(refused));
            Value::records(&field.comodel, ids.collect::<R<_>>()?, env())
        }
        ("float" | "monetary", x) => Value::Float(x.as_f64().ok_or_else(refused)?),
        ("integer" | "many2one_reference", x) => Value::Int(x.as_i64().ok_or_else(refused)?),
        (_, Json::Bool(b)) => Value::Bool(*b),
        ("date", Json::String(s)) => Value::Date(Date::parse(s)?),
        ("datetime", Json::String(s)) => Value::DateTime(Rc::new(DateTime::parse(s)?)),
        ("json" | "properties_definition", x) => decode_json(x),
        // What Odoo keeps of a document is safe to be shown.
        ("html", Json::String(s)) if !s.is_empty() => Value::Markup(s.as_str().into()),
        (_, Json::String(s)) => Value::str(s.as_str()),
        _ => return Err(refused()),
    }))
}

/// The same from a cell that a nearer tier has, where most need no more than a look.
fn decode_near(
    columns: &Types,
    (name, field): (&str, &Field),
    cell: Near<'_>,
    env: &Rc<Env>,
) -> R<Option<Value>> {
    let is_plain = |text: &str| text.ends_with(|c: char| c.is_ascii_digit());
    Ok(Some(match (field.kind.as_str(), cell) {
        (_, Near::Null) => return Ok(None),
        ("many2one", Near::Int(id)) => {
            let id = Some(id).filter(|id| *id != 0);
            Value::records(&field.comodel, id.into_iter().collect(), Rc::clone(env))
        }
        ("integer" | "many2one_reference", Near::Int(i)) => Value::Int(i),
        // Not `NaN`, which JSON has as a string.
        ("float" | "monetary", Near::Number(x)) if is_plain(x) => {
            let refused = |_| Exc::not_lowered(format!("{x} in the {name}"));
            Value::Float(x.parse().map_err(refused)?)
        }
        ("boolean", Near::Bool(b)) => Value::Bool(b),
        ("date", Near::Text(text)) => Value::Date(Date::parse(text)?),
        ("datetime", Near::Time(text)) => Value::DateTime(Rc::new(DateTime::parse(text)?)),
        ("html", Near::Text(text)) if !text.is_empty() => Value::Markup(text.into()),
        ("char" | "text" | "selection", Near::Text(text)) => Value::str(text),
        (_, cell) => {
            let what = || Exc::not_lowered(format!("{cell:?} in the {} {name}", field.kind));
            let json = match cell.json().ok_or_else(what)? {
                Json::Object(mut texts) if is_translated(columns, name, field) => {
                    texts.remove("en_US").unwrap_or_default()
                }
                json => json,
            };
            return decode(field, &json);
        }
    }))
}

/// The content of a file as its column takes it, or nothing.
fn of_bytes(field: &Field, value: Option<&Value>) -> Option<Json> {
    match value {
        None | Some(Value::None | Value::Bool(false)) => Some(Json::Null),
        Some(Value::Bytes(bytes)) if field.kind == "binary" => {
            let mut text = String::from("\\x");
            for byte in bytes.iter() {
                let _ = write!(text, "{byte:02x}");
            }
            Some(text.into())
        }
        Some(_) => None,
    }
}

fn encode_json(value: &Value) -> R<Json> {
    Ok(match value {
        Value::Dict(_) | Value::FrozenDict(_) => {
            let items: Vec<(Value, Value)> = value.with_dict(|d| {
                let items = d.map.iter();
                items.map(|(k, v)| (k.0.clone(), v.clone())).collect()
            });
            let mut out = Map::new();
            for (key, value) in items {
                let Value::Str(key) = key else {
                    return Err(Exc::not_lowered("a key in JSON that is no string"));
                };
                out.insert(key.to_string(), encode_json(&value)?);
            }
            Json::Object(out)
        }
        Value::List(items) => {
            let items = items.borrow();
            Json::Array(items.iter().map(encode_json).collect::<R<_>>()?)
        }
        Value::Int(i) => json!(i),
        Value::Float(x) => json!(x),
        Value::Str(s) | Value::Markup(s) => json!(&**s),
        Value::Bool(b) => json!(b),
        Value::None => Json::Null,
        other => {
            return Err(Exc::not_lowered(format!(
                "a '{}' in JSON",
                other.type_name()
            )))
        }
    })
}

/// The name of the slot that has a company dependent field of one company.
fn of_company(name: &str, company: i64) -> String {
    format!("{name}@{company}")
}

/// A column as SQL reads it: of a translated text what it is in English.
pub(super) fn in_english(columns: &Types, alias: &str, name: &str, field: &Field) -> String {
    if is_translated(columns, name, field) {
        format!("({alias}.\"{name}\" ->> 'en_US')")
    } else {
        format!("{alias}.\"{name}\"")
    }
}

/// Whether a stored field of the row is read with the others: it has a column, or it is a
/// many2many that shows all there is.
fn is_read(columns: &Types, (name, field): (&str, &Field)) -> bool {
    let is_kept = field.stored && !NOT_READ.contains(&field.kind.as_str());
    is_kept
        && !field.company_dependent
        && match field.relation {
            Some(_) => !has_domain(field),
            None => columns.contains_key(name),
        }
}

/// Put a value of the database where the store has none of its own.
fn take(known: &mut Values<'_, Row, Slot>, at: usize, field: Option<&Field>, value: Option<Value>) {
    let (row, slot) = (known.own(at), known.get(at));
    // What a new record has not computed yet is not known to the database.
    let waits = row.created
        && slot.is_none()
        && field.is_some_and(|f| !(f.compute.is_empty() && f.related.is_empty()));
    let has_one = slot.is_some_and(|slot| slot.state != State::Cleared);
    if !row.present || has_one || waits {
        return;
    }
    let slot = match value {
        Some(value) => Slot::of(field, value),
        None => Slot::null(),
    };
    let slot = Slot {
        loaded: true,
        ..slot
    };
    known.insert(at, slot);
}

/// Whether a column has a text for each language.
fn is_translated(columns: &Types, name: &str, field: &Field) -> bool {
    let is_text = matches!(field.kind.as_str(), "char" | "text" | "html");
    is_text && columns.get(name).is_some_and(|kind| kind == "jsonb")
}

impl Store {
    pub(super) fn live(&self) -> Option<&Live> {
        self.0.live.as_ref()
    }

    // ── reading ───────────────────────────────────────────────────────────

    /// How SQL reads a field of the row `t` that [`is_read`].
    fn expression(&self, live: &Live, columns: &Types, (name, field): (&str, &Field)) -> R<String> {
        let links = self.with_links(live, field, |links| links.sql("t.id"))?;
        Ok(links.unwrap_or_else(|| in_english(columns, "t", name, field)))
    }

    /// The table of a many2many, asked from the side of the field.
    fn with_links<T>(
        &self,
        live: &Live,
        field: &Field,
        ask: impl FnOnce(&Links<'_>) -> T,
    ) -> R<Option<T>> {
        let Some((relation, one, other)) = &field.relation else {
            return Ok(None);
        };
        let order = self.0.registry.order(&field.comodel).unwrap_or_default();
        let known = live.columns(&field.comodel)?;
        let order: Vec<(&str, bool)> = order
            .iter()
            .filter(|(f, _)| known.is_some_and(|known| known.contains_key(f)))
            .map(|(f, down)| (f.as_str(), *down))
            .collect();
        Ok(Some(ask(&Links {
            relation,
            one,
            other,
            to: &self.0.registry.table(&field.comodel),
            order: &order,
        })))
    }

    /// Load what the database has of these records and the store does not.
    pub(super) fn fetch(&self, live: &Live, model: &str, ids: &[i64]) -> R<()> {
        let Some(columns) = live.columns(model)?.filter(|_| !ids.is_empty()) else {
            return Ok(());
        };
        let fields = self.0.registry.fields(model);
        let fields: Vec<(&str, &Field)> = fields.filter(|of| is_read(columns, *of)).collect();
        let ids = &match ids {
            [id] => {
                let all = live.with_others(model, *id);
                let rows = self.0.rows.borrow();
                let rows = rows.get(model);
                let is_known = |id: &i64| rows.is_some_and(|rows| rows.contains(*id));
                let others = all[1..].iter().filter(|id| !is_known(id));
                let others = others.map(|id| (model.to_owned(), *id));
                live.unasked.borrow_mut().extend(others);
                all
            }
            ids => ids.to_vec(),
        };
        // The cells of each row, in the order of these fields.
        let read = |fields: &[(&str, &Field)]| -> R<Vec<(i64, Vec<Json>)>> {
            let sql = |of: &(&str, &Field)| {
                let sql = self.expression(live, columns, *of)?;
                Ok(format!(", {sql} AS \"{}\"", of.0))
            };
            let rows = live.run(&format!(
                "SELECT row_to_json(q) FROM (SELECT t.id{} FROM {} t WHERE t.id = ANY({}) ORDER BY t.id) q",
                fields.iter().map(sql).collect::<R<String>>()?,
                self.0.registry.table(model),
                list(ids)
            ))?;
            let row = |mut row: Vec<Cell>| match (row.pop(), row.is_empty()) {
                (Some(Cell::Json(mut row)), true) => {
                    let id = row["id"].as_i64().unwrap_or_default();
                    // One of them can be the id itself.
                    let cells = fields.iter().map(|(name, _)| match *name {
                        "id" => row["id"].clone(),
                        name => row[name].take(),
                    });
                    Ok((id, cells.collect()))
                }
                _ => Err(Exc::type_error("a row of the database")),
            };
            rows.rows.into_iter().map(row).collect()
        };
        let at = 0..fields.len();
        let (lists, own): (Vec<usize>, Vec<usize>) =
            at.partition(|at| fields[*at].1.relation.is_some());
        let names: Vec<&str> = own.iter().map(|at| fields[*at].0).collect();
        let nothing = || -> Vec<Vec<Option<Value>>> {
            let mut all = Vec::new();
            all.resize_with(fields.len(), || Vec::with_capacity(ids.len()));
            all
        };
        let (mut all, env) = (nothing(), Rc::default());
        let table = self.0.registry.table(model);
        let near = live.near_rows(&table, ids, &names, |column, cell| {
            let at = own[column];
            all[at].push(decode_near(columns, fields[at], cell, &env)?);
            Ok(())
        })?;
        let there = match near {
            None => {
                all = nothing();
                let mut there = Vec::new();
                for (id, cells) in read(&fields)? {
                    there.push(id);
                    for ((all, cell), (_, field)) in all.iter_mut().zip(&cells).zip(&fields) {
                        all.push(decode(field, cell)?);
                    }
                }
                there
            }
            Some(there) => {
                // The lists are no columns: those of a table that is not near are asked
                // of the database.
                let mut far = Vec::new();
                for at in lists.iter().filter(|_| !there.is_empty()) {
                    let (_, field) = fields[*at];
                    let near = self.with_links(live, field, |of| live.near_links(of, &there))?;
                    let Some(near) = near.transpose()?.flatten() else {
                        far.push(*at);
                        continue;
                    };
                    let near = near.into_iter();
                    let near = near.map(|ids| Value::records(&field.comodel, ids, Rc::clone(&env)));
                    all[*at] = near.map(Some).collect();
                }
                if !far.is_empty() {
                    let of: Vec<(&str, &Field)> = far.iter().map(|at| fields[*at]).collect();
                    let rows = read(&of)?;
                    if !rows.iter().map(|(id, _)| id).eq(&there) {
                        return Err(Exc::type_error("two answers for other rows"));
                    }
                    for (_, cells) in &rows {
                        for (at, cell) in far.iter().zip(cells) {
                            all[*at].push(decode(fields[*at].1, cell)?);
                        }
                    }
                }
                there
            }
        };
        // What a field of all these leads to is read together too, and what is in a list.
        for ((_, field), all) in fields.iter().zip(&all) {
            if field.kind == "many2one" {
                let to = all.iter().flatten().filter_map(|value| match value {
                    Value::Records(to) => to.ids.first().copied(),
                    _ => None,
                });
                let to: BTreeSet<i64> = to.collect();
                let to: Vec<i64> = to.into_iter().collect();
                live.together(&field.comodel, &to);
            }
        }
        for row in 0..there.len() {
            for at in &lists {
                if let Some(Value::Records(all)) = &all[*at][row] {
                    live.together(&all.model, &all.ids);
                }
            }
        }
        // A field is looked up once, and then it is a value and a bit for each record.
        let (mut kept, mut known) = (live.kept.borrow_mut(), self.0.rows.borrow_mut());
        let (kept, known) = (kept.table(model), known.table(model));
        let at = |id: &i64| {
            let kept = kept.or_insert_with(*id, || ()).row();
            (kept, known.or_insert_with(*id, Row::found).row())
        };
        let at: Vec<(usize, usize)> = there.iter().map(at).collect();
        for ((name, field), values) in fields.iter().zip(all) {
            let (mut kept, mut known) = (kept.column(name), known.column(name));
            for ((in_kept, in_known), value) in at.iter().zip(values) {
                kept.insert(*in_kept, value.clone());
                take(&mut known, *in_known, Some(field), value);
            }
        }
        Ok(())
    }

    /// Load a many2many field that shows only what its domain says, which Odoo
    /// asks for with a search.
    pub(super) fn load_shown(
        &self,
        ctx: &Ctx,
        live: &Live,
        (model, id): (&str, i64),
        field: &Field,
    ) -> R<()> {
        let Some((relation, one, other)) = field.relation.as_ref().filter(|_| has_domain(field))
        else {
            return Ok(());
        };
        let linked = ids_of(live.run(&format!(
            "SELECT {other} FROM {relation} WHERE {one} = {id}"
        ))?)?;
        let mut context = (*self.env().context).clone();
        context.insert(Value::str("active_test"), Value::Bool(false))?;
        if let Some(own) = field.own.get("context") {
            ops::update(&mut context, &plain(own)?)?;
        }
        let env = Rc::new(Env {
            context: Rc::new(context),
            ..(*self.env()).clone()
        });
        let linked = Value::list(linked.into_iter().map(Value::Int).collect());
        let mut domain = vec![Value::tuple(vec![
            Value::str("id"),
            Value::str("in"),
            linked,
        ])];
        if let Value::Tuple(own) = plain(&field.own["domain"])? {
            domain.extend(own.iter().cloned());
        }
        let all = Value::records(&field.comodel, Vec::new(), env);
        let domain = Args::new().pos(Value::list(domain));
        let Value::Records(found) = ops::call_method(ctx, &all, "search", domain)? else {
            return Err(Exc::type_error("search() finds records"));
        };
        let shown = Value::records(&field.comodel, found.ids.to_vec(), self.env());
        let mut kept = live.kept.borrow_mut();
        let mut kept = kept.table(model).or_insert_with(id, || ());
        kept.insert(&field.name, Some(shown.clone()));
        self.take(model, id, &field.name, Some(shown));
        Ok(())
    }

    /// Load a binary field that Odoo keeps as an attachment: `False` when the
    /// record has none, and its contents in base64, as Odoo gives them, from
    /// the database or from Odoo's filestore. Without a filestore, what it has
    /// is not read.
    pub(super) fn load_attached(
        &self,
        live: &Live,
        (model, id): (&str, i64),
        field: &Field,
    ) -> R<()> {
        let column = live
            .columns(model)?
            .is_some_and(|columns| columns.contains_key(&field.name));
        if field.kind != "binary" {
            return Ok(());
        }
        if column {
            return self.load_bytes(live, (model, id), field);
        }
        let found = live.run(&format!(
            "SELECT translate(encode(db_datas, 'base64'), E'\\n', ''), store_fname FROM ir_attachment WHERE res_model = {} AND res_field = {} AND res_id = {id} LIMIT 1",
            quoted(model)?,
            quoted(&field.name)?
        ))?;
        let contents = match found.rows.first().map(|row| &**row) {
            None => None,
            Some([Cell::Text(contents), _]) => Some(contents.clone()),
            Some([_, Cell::Text(file)]) => match live.file(file)? {
                Some(contents) => Some(contents),
                None => {
                    return Err(Exc::not_lowered(format!(
                        "the contents of {model}({id}).{}, which a filestore has that is not given",
                        field.name
                    )));
                }
            },
            // An attachment without contents.
            Some(_) => None,
        };
        let value = match contents {
            Some(contents) if !contents.is_empty() => Value::Bytes(contents.as_bytes().into()),
            _ => Value::Bool(false),
        };
        self.took(live, (model, id), field, value);
        Ok(())
    }

    /// Load a binary field that has a column, which is read only when somebody asks for
    /// it.
    fn load_bytes(&self, live: &Live, (model, id): (&str, i64), field: &Field) -> R<()> {
        let table = self.0.registry.table(model);
        let found = live.run(&format!(
            "SELECT encode(\"{}\", 'hex') FROM {table} WHERE id = {id}",
            field.name
        ))?;
        let value = match found.rows.first().map(|row| &**row) {
            Some([Cell::Text(hex)]) => {
                let digits = |at: usize| hex.get(at..at + 2);
                let one = |at| u8::from_str_radix(digits(at).unwrap_or_default(), 16);
                let bytes: Result<Vec<u8>, _> = (0..hex.len()).step_by(2).map(one).collect();
                let bytes = bytes.map_err(|e| Exc::type_error(e.to_string()))?;
                Value::Bytes(bytes.into())
            }
            _ => Value::Bool(false),
        };
        self.took(live, (model, id), field, value);
        Ok(())
    }

    /// The database has this value.
    fn took(&self, live: &Live, (model, id): (&str, i64), field: &Field, value: Value) {
        let mut kept = live.kept.borrow_mut();
        let mut kept = kept.table(model).or_insert_with(id, || ());
        kept.insert(&field.name, Some(value.clone()));
        self.take(model, id, &field.name, Some(value));
    }

    /// Put a value of the database where the store has none of its own.
    fn take(&self, model: &str, id: i64, name: &str, value: Option<Value>) {
        let field = self.0.registry.field(model, name);
        let mut rows = self.0.rows.borrow_mut();
        let rows = rows.table(model);
        let at = rows.or_insert_with(id, Row::found).row();
        take(&mut rows.column(name), at, field, value);
    }

    /// Whether a record is in the store, and in the database if it was not.
    pub(super) fn is_there(&self, model: &str, id: i64) -> R<bool> {
        let known = |store: &Self| {
            let rows = store.0.rows.borrow();
            let row = rows.get(model).and_then(|rows| rows.get(id));
            row.map(|row| row.present)
        };
        if let Some(present) = known(self) {
            return Ok(present);
        }
        match self.live() {
            Some(live) if id > 0 => self.fetch(live, model, &[id])?,
            _ => {}
        }
        Ok(known(self) == Some(true))
    }

    /// The same, for what cannot be done to one that is not there.
    pub(super) fn must_be_there(&self, model: &str, id: i64) -> R<()> {
        if self.live().is_none() || self.is_there(model, id)? {
            return Ok(());
        }
        let what = format!("Record does not exist or has been deleted.\n(Record: {model}({id},))");
        Err(Exc::new("odoo.exceptions.MissingError", what))
    }

    /// The ids of the records of a model that were made in this transaction
    /// and are still there.
    pub fn made(&self, model: &str) -> Vec<i64> {
        let rows = self.0.rows.borrow();
        let rows = rows.get(model).into_iter().flat_map(Table::iter);
        let made = rows.filter(|(id, row)| *id > 0 && row.made && row.present);
        made.map(|(id, _)| id).collect()
    }

    /// The value of a company dependent field for the company of `env`.
    pub(super) fn of_company(
        &self,
        live: &Live,
        model: &str,
        id: i64,
        field: &Field,
        env: &Rc<Env>,
    ) -> R {
        let company = env.company.unwrap_or(self.0.company);
        let own = of_company(&field.name, company);
        if let Some(slot) = self.slot(model, id, &own) {
            return Ok(slot.shown(field, env));
        }
        let defaults = self.defaults_of(live, company, SUPERUSER)?;
        let table = self.0.registry.table(model);
        let own_value = match live.near_object(&table, id, &field.name)? {
            Some(of_each) => of_each.get(company.to_string()).cloned(),
            None => {
                let rows = live.run(&format!(
                    "SELECT \"{}\" -> '{company}' FROM {table} WHERE id = {id}",
                    field.name
                ))?;
                match rows.rows.first().and_then(|row| row.first()) {
                    Some(Cell::Json(value)) => Some(value.clone()),
                    _ => None,
                }
            }
        };
        let default = || {
            defaults
                .get(&(model.to_owned(), field.name.clone()))
                .cloned()
        };
        let value = own_value.or_else(default).unwrap_or(Json::Null);
        self.take(model, id, &own, decode(field, &value)?);
        let slot = self.slot(model, id, &own);
        Ok(slot.map_or_else(|| Self::empty(field, env), |slot| slot.shown(field, env)))
    }

    /// Set a company dependent field for the company of `env`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn assign_of_company(
        &self,
        ctx: &Ctx,
        live: &Live,
        model: &str,
        id: i64,
        field: &Field,
        value: &Value,
        env: &Rc<Env>,
    ) -> R<()> {
        let name = &field.name;
        // What leads to a record is followed from a list on its other side too.
        let mut lists = self.0.registry.fields(&field.comodel);
        if lists.any(|(_, list)| {
            list.kind == "one2many" && list.comodel == model && list.inverse_name == *name
        }) {
            return Err(Exc::not_lowered(format!(
                "writing {model}.{name}, a record that each company has its own of"
            )));
        }
        let value = self.convert(ctx, &single(model, id, env), name, value)?;
        if self.of_company(live, model, id, field, env)?.py_eq(&value) {
            return Ok(());
        }
        let own = of_company(name, env.company.unwrap_or(self.0.company));
        self.put_slot(model, id, &own, Slot::of(Some(field), value));
        self.mark_after(model, id, name);
        Ok(())
    }

    /// What the column of a company dependent field has when these companies have
    /// new values. It says nothing of a company whose value is the default, as
    /// Odoo's `_write_multi` leaves it out, nor of one that is gone.
    fn of_companies(
        &self,
        ctx: &Ctx,
        live: &Live,
        model: &str,
        id: i64,
        field: &Field,
        new: Map<String, Json>,
    ) -> R<Json> {
        let table = self.0.registry.table(model);
        let sql = format!("SELECT \"{}\" FROM {table} WHERE id = {id}", field.name);
        let rows = live.run(&sql)?;
        let mut all = match rows.rows.first().and_then(|row| row.first()) {
            Some(Cell::Json(Json::Object(all))) => all.clone(),
            _ => Map::new(),
        };
        all.extend(new);
        let companies = ids_of(live.run("SELECT id FROM res_company ORDER BY id")?)?;
        let mut kept = Map::new();
        for company in companies {
            let Some(value) = all.remove(&company.to_string()) else {
                continue;
            };
            let defaults = self.defaults_of(live, company, SUPERUSER)?;
            let default = defaults.get(&(model.to_owned(), field.name.clone()));
            let default = decode(field, default.unwrap_or(&Json::Null))?;
            let default = default.unwrap_or(Value::Bool(false));
            let default = self.encode(ctx, model, id, field, &default)?;
            let same = match (value.as_i64(), default.as_i64()) {
                // A float has not every whole number.
                (Some(a), Some(b)) => a == b,
                _ => match (value.as_f64(), default.as_f64()) {
                    (Some(a), Some(b)) => a.total_cmp(&b).is_eq(),
                    _ => value == default,
                },
            };
            if !same {
                kept.insert(company.to_string(), value);
            }
        }
        Ok(match kept.is_empty() {
            true => Json::Null,
            false => Json::Object(kept),
        })
    }

    /// The language of an environment, for a stored text that English is not the
    /// answer for.
    pub(super) fn other_language(&self, field: &Field, env: &Env) -> Option<Rc<str>> {
        if !field.stored || !field.is_translated() {
            return None;
        }
        match env.context.get(&Value::str("lang")) {
            Some(Value::Str(lang)) if !lang.is_empty() && **lang != *"en_US" => Some(lang.clone()),
            _ => None,
        }
    }

    /// The text of a record in a language, or in English where it has none.
    pub(super) fn of_language(
        &self,
        ctx: &Ctx,
        live: &Live,
        (model, id): (&str, i64),
        field: &Field,
        language: &str,
        env: &Rc<Env>,
    ) -> R {
        let name = &field.name;
        let own = format!("{name}@{language}");
        let unwritten = self.unwritten(live, model, id)?;
        let is_of = |text: &str| text.split('@').next() == Some(name);
        match unwritten.iter().find(|(text, _)| is_of(text)) {
            Some((text, _)) if *text == own => {}
            // It is gone in all of them.
            Some((text, None)) if text == name => return Ok(Self::empty(field, env)),
            Some(_) if !live.has(model, id) => {}
            // The database has what is left of the others.
            Some(_) => self.store_row(ctx, live, model, id, false)?,
            None => {}
        }
        if self.slot(model, id, &own).is_none() {
            let table = self.0.registry.table(model);
            let value = match live.near_object(&table, id, name)? {
                Some(texts) => {
                    let text = |language: &str| texts.get(language).filter(|text| !text.is_null());
                    let text = text(language).or_else(|| text("en_US"));
                    text.cloned().unwrap_or_default()
                }
                None => {
                    let rows = live.run(&format!(
                        "SELECT COALESCE(\"{name}\" ->> {}, \"{name}\" ->> 'en_US') FROM {table} WHERE id = {id}",
                        quoted(language)?
                    ))?;
                    match rows.rows.first().and_then(|row| row.first()) {
                        Some(Cell::Text(value)) => Json::String(value.clone()),
                        _ => Json::Null,
                    }
                }
            };
            self.take(model, id, &own, decode(field, &value)?);
        }
        let slot = self.slot(model, id, &own);
        Ok(slot.map_or_else(|| Self::empty(field, env), |slot| slot.shown(field, env)))
    }

    /// What the column of a translated text has: a text for each language.
    fn stored_texts(&self, live: &Live, model: &str, id: i64, name: &str) -> R<Map<String, Json>> {
        let table = self.0.registry.table(model);
        let rows = live.run(&format!("SELECT \"{name}\" FROM {table} WHERE id = {id}"))?;
        Ok(match rows.rows.first().and_then(|row| row.first()) {
            Some(Cell::Json(Json::Object(texts))) => texts.clone(),
            _ => Map::new(),
        })
    }

    /// Whether the language is there for users. What nobody reads in English is written in
    /// English too.
    fn speaks_english(live: &Live) -> R<bool> {
        let rows = live.run("SELECT id FROM res_lang WHERE code = 'en_US' AND active")?;
        Ok(!rows.rows.is_empty())
    }

    /// `BaseString.write`: a text that is stored gets a new one in the language of `env`,
    /// and where there is none yet or none is left, in all.
    pub(super) fn assign_text(
        &self,
        ctx: &Ctx,
        live: &Live,
        (model, id): (&str, i64),
        field: &Field,
        value: &Value,
        env: &Rc<Env>,
    ) -> R<()> {
        let name = &field.name;
        let value = self.convert(ctx, &single(model, id, env), name, value)?;
        if self.read(ctx, model, id, name, env)?.py_eq(&value) {
            return Ok(());
        }
        let language = self.other_language(field, env);
        let own = language.map(|language| format!("{name}@{language}"));
        // What was given in another language is stored before.
        let is_of = |text: &str| text.split('@').next() == Some(name);
        let waits = self.unwritten(live, model, id)?;
        if live.has(model, id) && waits.iter().any(|(text, _)| is_of(text)) {
            self.store_row(ctx, live, model, id, false)?;
        }
        // A text that was read can be that of another language, which this one changes.
        self.forget_languages(model, id, name, |slot| slot.loaded);
        let stored = self.stored_texts(live, model, id, name)?;
        let is_none = matches!(value, Value::None | Value::Bool(false));
        // The terms of a text in HTML keep their translations.
        if field.lacks("translate") && !is_none && !stored.is_empty() {
            let this = own.as_deref().map_or("en_US", |own| &own[name.len() + 1..]);
            let mut texts = Dict::default();
            for (language, text) in &stored {
                texts.insert(Value::str(language.as_str()), plain(text)?)?;
            }
            let given = Args::new()
                .pos(Value::dict(texts))
                .pos(value.clone())
                .pos(Value::str(this));
            let record = single(model, id, env);
            let changed = ops::call_method(ctx, &record, "_terms_changed", given)?;
            let changed: Vec<_> = changed.with_dict(|texts| {
                let each = texts.map.iter();
                each.map(|(key, text)| (key.0.clone(), text.clone()))
                    .collect()
            });
            for (language, text) in changed {
                let slot = Slot::of(Some(field), text);
                match &language {
                    Value::Str(language) if &**language == "en_US" => {
                        self.put_slot(model, id, name, slot);
                    }
                    language => {
                        let language = ruff_python_polyfill::format::str(language);
                        self.put_slot(model, id, &format!("{name}@{language}"), slot);
                    }
                }
            }
            live.changed(model, id);
            self.mark_after(model, id, name);
            return Ok(());
        }
        let slot = Slot::of(Some(field), value);
        if is_none || stored.is_empty() || own.is_none() {
            self.put_slot(model, id, name, slot.clone());
        }
        match own {
            // None is left in any of them.
            _ if is_none => self.forget_languages(model, id, name, |_| true),
            Some(own) => self.put_slot(model, id, &own, slot),
            None => {}
        }
        live.changed(model, id);
        self.mark_after(model, id, name);
        Ok(())
    }

    /// Forget such texts of languages that are here of a field.
    fn forget_languages(&self, model: &str, id: i64, name: &str, such: fn(&Slot) -> bool) {
        let mut rows = self.0.rows.borrow_mut();
        if let Some(mut row) = rows.get_mut(model).and_then(|rows| rows.get_mut(id)) {
            row.each(|of, slot| {
                if of.split_once('@').is_some_and(|(of, _)| of == name) && such(slot) {
                    slot.clear();
                }
            });
        }
    }

    /// What `ir.default` has for a user in a company.
    pub(super) fn defaults_of(&self, live: &Live, company: i64, user: i64) -> R<Rc<Defaults>> {
        let known = live.defaults.borrow().get(&(company, user)).cloned();
        if let Some(defaults) = known {
            return Ok(defaults);
        }
        let defaults = Rc::new(self.defaults(live, company, user)?);
        let mut all = live.defaults.borrow_mut();
        all.insert((company, user), Rc::clone(&defaults));
        Ok(defaults)
    }

    fn defaults(&self, live: &Live, company: i64, user: i64) -> R<Defaults> {
        let rows = live.run(&format!(
            "SELECT DISTINCT ON (f.model, f.name) f.model::text, f.name::text, d.json_value::json
               FROM ir_default d JOIN ir_model_fields f ON f.id = d.field_id
              WHERE COALESCE(d.user_id, {user}) = {user} AND d.condition IS NULL AND COALESCE(d.company_id, {company}) = {company}
              ORDER BY f.model, f.name, d.user_id NULLS LAST, d.company_id NULLS LAST, d.id"
        ))?;
        let mut out = BTreeMap::new();
        for row in rows.rows {
            if let [Cell::Text(model), Cell::Text(field), Cell::Json(value)] = &*row {
                out.insert((model.clone(), field.clone()), value.clone());
            }
        }
        Ok(out)
    }

    /// Load every record of `model` whose many2one `name` is `owner`, and answer which were
    /// not known.
    pub(super) fn load_lines(
        &self,
        live: &Live,
        model: &str,
        name: &str,
        owner: i64,
    ) -> R<Vec<i64>> {
        let place = (model.to_owned(), owner, name.to_owned());
        if owner <= 0 || live.is_whole(model, name, owner) {
            return Ok(Vec::new());
        }
        let columns = live.columns(model)?;
        if !columns.is_some_and(|columns| columns.contains_key(name)) {
            return Err(Exc::not_lowered(format!(
                "the records of {model} by {name}, which has no column"
            )));
        }
        let table = self.0.registry.table(model);
        let ids = match live.near_ids(&table, name, owner)? {
            Some(ids) => ids,
            None => ids_of(live.run(&format!(
                "SELECT id FROM {table} WHERE \"{name}\" = {owner}"
            ))?)?,
        };
        let unknown: Vec<i64> = {
            let rows = self.0.rows.borrow();
            let rows = rows.get(model);
            let is_known = |id: &i64| {
                let row = rows.and_then(|rows| rows.get(*id));
                row.is_some_and(|row| !row.present || row.slot(name).is_some())
            };
            ids.into_iter().filter(|id| !is_known(id)).collect()
        };
        self.fetch(live, model, &unknown)?;
        live.lead_to(model, name, &unknown);
        live.whole.borrow_mut().insert(place);
        Ok(unknown)
    }

    /// A stored value that is to be computed again must be known to be marked.
    pub(super) fn load_to_compute(&self, model: &str, id: i64, name: &str) {
        let (Some(live), Some(field)) = (self.live(), self.0.registry.field(model, name)) else {
            return;
        };
        let known = self.is_new(model, id) || self.slot(model, id, name).is_some();
        if known || id <= 0 || !field.stored {
            return;
        }
        if let Err(e) = self.fetch(live, model, &[id]) {
            live.failed.borrow_mut().get_or_insert(e);
        }
    }

    /// Load the records from which a path of relations leads to one, so that
    /// they can be told that it changed.
    pub(super) fn load_dependents(
        &self,
        live: &Live,
        dependent: &Dependent,
        id: i64,
        earlier: &Held,
    ) {
        if self.is_searched(dependent) {
            // What a method computes or a write gives when the change is
            // made is not computed again because of it, as in Odoo, which
            // looks for what depends on a change when it is made.
            // And what was held when the change that led here was made.
            let held = earlier.after(&self.held_now());
            // Of several changes that wait for one search, each marks what it
            // does not hold: only what all of them hold stays as it is.
            // They are searched for in the order in which they came to wait.
            let mut later = live.later.borrow_mut();
            let waiting = later
                .iter_mut()
                .find(|((known, of), _)| known == dependent && *of == id);
            match waiting {
                Some((_, earlier)) => earlier.and(held),
                None => {
                    later.push(((dependent.clone(), id), held));
                    let since = self.0.since.get().unwrap_or(self.0.stamps.get());
                    let asked = ((dependent.clone(), id), since);
                    live.asked.borrow_mut().push(asked);
                }
            }
            return;
        }
        if let Err(e) = self.load_path(None, live, dependent, id) {
            live.failed.borrow_mut().get_or_insert(e);
        }
    }

    /// The same, where a field on the path may have to be searched for, and
    /// the stored records that the path leads from, in the order in which they
    /// were come to.
    fn load_path(
        &self,
        ctx: Option<&Ctx>,
        live: &Live,
        dependent: &Dependent,
        id: i64,
    ) -> R<Vec<i64>> {
        {
            let mut models = vec![dependent.model.as_str()];
            for part in &dependent.path {
                let last = models[models.len() - 1];
                match self.0.registry.field(last, part) {
                    Some(field) => models.push(&field.comodel),
                    None => return Ok(Vec::new()),
                }
            }
            let mut ids = vec![id];
            for (model, part) in models.iter().zip(&dependent.path).rev() {
                let Some(field) = self.0.registry.field(model, part) else {
                    return Ok(Vec::new());
                };
                let mut from = Vec::new();
                // One that is not kept is searched for, where that can be. It
                // is not read: Odoo does not, and to read it would compute
                // what it reads before its turn.
                if let (Some(ctx), true) = (ctx, Self::is_found_by_search(field)) {
                    let stored: Vec<i64> = ids.into_iter().filter(|id| *id > 0).collect();
                    ids = self.leading_by_search(ctx, model, part, &stored)?;
                    continue;
                }
                for id in ids.into_iter().filter(|id| *id > 0) {
                    match (field.kind.as_str(), &field.relation) {
                        ("one2many", _) => {
                            if !self.is_there(&field.comodel, id)? {
                                continue;
                            }
                            live.is_read(&field.comodel, id, &field.inverse_name);
                            let owner = self.slot(&field.comodel, id, &field.inverse_name);
                            if let Some(Value::Records(r)) = owner.map(|slot| slot.value) {
                                from.extend(r.ids.iter().copied());
                            }
                        }
                        ("many2one", _) if field.stored && !field.company_dependent => {
                            let new = self.load_lines(live, model, part, id)?;
                            // Odoo knows the relation where it read a list, and where it
                            // searched only that they are there.
                            if !self.is_read_back(model, part, field) {
                                live.lead_to(model, "", &new);
                            }
                            from.extend(self.leading(model, part, id));
                        }
                        ("many2many", Some((table, one, other))) => {
                            let sql = format!("SELECT {one} FROM {table} WHERE {other} = {id}");
                            from.extend(ids_of(live.run(&sql)?)?);
                        }
                        // It is not kept, so nobody has it who is not loaded.
                        _ => return Ok(Vec::new()),
                    }
                }
                let mut seen = BTreeSet::new();
                from.retain(|id| seen.insert(*id));
                ids = from;
            }
            ids.retain(|id| *id > 0);
            for id in &ids {
                self.is_there(&dependent.model, *id)?;
            }
            Ok(ids)
        }
    }

    fn is_found_by_search(field: &Field) -> bool {
        !field.stored && field.kind != "one2many" && !field.search.is_empty()
    }

    /// Whether a field that is not kept leads from the dependent one, so that
    /// the database is asked which records it leads from.
    fn is_searched(&self, dependent: &Dependent) -> bool {
        let mut at = dependent.model.as_str();
        dependent.path.iter().any(|part| {
            let field = self.0.registry.field(at, part);
            field.is_some_and(|field| {
                at = &field.comodel;
                Self::is_found_by_search(field)
            })
        })
    }

    /// Whether a search is due that may find this field to be computed again.
    pub(super) fn may_be_due(&self, live: &Live, model: &str, name: &str) -> bool {
        let later = live.later.borrow();
        let mut later = later.iter().map(|((dependent, _), _)| dependent);
        later.any(|d| d.model == model && d.field == name)
    }

    /// Search for what depends on the changes so far. A search writes out what
    /// it reads, so there must be no record that is only half made.
    ///
    /// While a method computes the search waits, unless it is `now` or never:
    /// what is about to be deleted leads to nothing afterwards.
    pub(super) fn settle_later(&self, ctx: &Ctx, live: &Live, now: bool) -> R<()> {
        let searched = self.search_later(ctx, live, now);
        self.turns_by(&self.0.deferred.borrow());
        if !live.has_later() {
            self.0.deferred.borrow_mut().clear();
        }
        searched
    }

    fn search_later(&self, ctx: &Ctx, live: &Live, now: bool) -> R<()> {
        let mut done = BTreeSet::new();
        // A search reads fields that a method may be computing right now, and
        // would find nothing through one of those. Odoo searches when the
        // change is made, which is before any of them runs.
        while live.unfinished.get() == 0 && (now || self.0.computing.borrow().is_empty()) {
            let next = {
                let mut later = live.later.borrow_mut();
                (!later.is_empty()).then(|| later.remove(0))
            };
            let Some(((dependent, id), held)) = next else {
                break;
            };
            if !done.insert((dependent.clone(), id)) {
                continue;
            }
            // Odoo made the search when the change was made: what came to be
            // due since is not computed by it.
            let asked = {
                let mut asked = live.asked.borrow_mut();
                let at = asked
                    .iter()
                    .position(|((d, of), _)| *d == dependent && *of == id);
                at.map(|at| asked.remove(at).1)
            };
            let before = self.0.frontier.replace(asked);
            // Nothing leads to one that is gone. What did was found before.
            let found = self
                .is_there(self.end_of(&dependent), id)
                .and_then(|there| match there {
                    true => self.load_path(Some(ctx), live, &dependent, id).map(Some),
                    false => Ok(None),
                });
            self.0.frontier.set(before);
            let found = match found {
                Ok(Some(found)) => found,
                Ok(None) => continue,
                // It stays due, for a savepoint may take the error back.
                Err(e) => {
                    // With when it first came to wait, so that what became
                    // due after that still waits when it is searched again.
                    if let Some(stamp) = asked {
                        let again = ((dependent.clone(), id), stamp);
                        live.asked.borrow_mut().insert(0, again);
                    }
                    live.later.borrow_mut().insert(0, ((dependent, id), held));
                    return Err(e);
                }
            };
            if let Some(field) = self.0.registry.field(&dependent.model, &dependent.field) {
                let mut seen = HashSet::new();
                let mut marked = self.mark_on(&dependent, field, found, &mut seen, &held);
                // And those that are only here, by what they have.
                marked.extend(self.mark(&dependent, field, &[id], &mut seen, &held));
                for place in marked {
                    self.spread(&mut seen, place, &held);
                }
            }
        }
        Ok(())
    }

    /// The model that the path of a dependent field leads to.
    fn end_of<'a>(&'a self, dependent: &'a Dependent) -> &'a str {
        let path = dependent.path.iter();
        path.fold(&dependent.model, |model, part| {
            let field = self.0.registry.field(model, part);
            field.map_or(model, |field| &field.comodel)
        })
    }

    /// The records of `model` whose field `name` leads to one of `owners`, as
    /// Odoo asks for them.
    fn leading_by_search(&self, ctx: &Ctx, model: &str, name: &str, owners: &[i64]) -> R<Vec<i64>> {
        if owners.is_empty() {
            return Ok(Vec::new());
        }
        let mut context = (*self.env().context).clone();
        context.insert(Value::str("active_test"), Value::Bool(false))?;
        let env = Env {
            su: true,
            context: Rc::new(context),
            ..(*self.env()).clone()
        };
        let owners = Value::list(owners.iter().map(|id| Value::Int(*id)).collect());
        let leaf = Value::tuple(vec![Value::str(name), Value::str("in"), owners]);
        let args = Args::new()
            .pos(Value::list(vec![leaf]))
            .kw("order", Value::str("id"));
        let all = Value::records(model, Vec::new(), Rc::new(env));
        match ops::call_method(ctx, &all, "search", args)? {
            Value::Records(found) => Ok(found.ids.to_vec()),
            _ => Err(Exc::type_error("search() finds records")),
        }
    }

    /// The loaded records of `model` whose many2one `name` is `owner`.
    fn leading(&self, model: &str, name: &str, owner: i64) -> Vec<i64> {
        let rows = self.0.rows.borrow();
        let leads = |row: Record<'_, Row, Slot>| match row.slot(name).map(|slot| &slot.value) {
            Some(Value::Records(r)) => r.ids.first() == Some(&owner),
            _ => false,
        };
        let rows = rows.get(model).into_iter().flat_map(Table::iter);
        rows.filter(|(_, row)| leads(*row))
            .map(|(id, _)| id)
            .collect()
    }

    // ── writing ───────────────────────────────────────────────────────────

    /// The id of a record that is about to be inserted.
    pub(super) fn next_of(&self, live: &Live, model: &str) -> R<i64> {
        let table = self.0.registry.table(model);
        let ids = live.run(&format!(
            "SELECT nextval(pg_get_serial_sequence('{table}', 'id'))"
        ))?;
        ids_of(ids)?
            .first()
            .copied()
            .ok_or_else(|| Exc::type_error(format!("{model} has no sequence")))
    }

    /// A value as its column takes it, which its class says.
    fn encode(&self, ctx: &Ctx, model: &str, id: i64, field: &Field, value: &Value) -> R<Json> {
        match (field.kind.as_str(), value) {
            ("many2one", Value::Records(r)) => {
                return Ok(r.ids.first().map_or(Json::Null, |id| json!(id)));
            }
            ("json", value) => return encode_json(value),
            _ => {}
        }
        let this = Value::Field(Rc::new((model.into(), field.name.as_str().into())));
        // Only an amount has its own way, by the currency of the record.
        let method = match field.kind.as_str() {
            "monetary" => "convert_to_column_insert",
            _ => "convert_to_column",
        };
        let args = Args::new()
            .pos(value.clone())
            .pos(single(model, id, &self.env()))
            .kw("validate", Value::Bool(false));
        Ok(match ops::call_method(ctx, &this, method, args)? {
            Value::None => Json::Null,
            Value::Int(i) => json!(i),
            Value::Float(x) => json!(x),
            Value::Bool(b) => json!(b),
            Value::Str(s) | Value::Markup(s) => json!(&*s),
            Value::Date(d) => json!(d.to_string()),
            Value::DateTime(at) => json!(at.to_string()),
            other => {
                return Err(Exc::not_lowered(format!(
                    "a '{}' in a column of {}",
                    other.type_name(),
                    field.kind
                )))
            }
        })
    }

    /// The stored values of a record that its row does not have.
    fn unwritten(&self, live: &Live, model: &str, id: i64) -> R<Vec<(String, Option<Value>)>> {
        let columns = live.columns(model)?;
        let rows = self.0.rows.borrow();
        let Some(row) = rows.get(model).and_then(|rows| rows.get(id)) else {
            return Ok(Vec::new());
        };
        let kept = live.kept.borrow();
        let kept = kept.get(model).and_then(|kept| kept.get(id));
        let mut out = Vec::new();
        for (name, slot) in row.iter() {
            let (of, company) = match name.split_once('@') {
                Some((of, company)) => (of, Some(company)),
                None => (name, None),
            };
            let Some(field) = self.0.registry.field(model, of) else {
                continue;
            };
            let has_place = field.relation.is_some() || columns.is_some_and(|c| c.contains_key(of));
            let elsewhere = match company {
                Some(_) => !field.company_dependent && !field.is_translated(),
                None => field.company_dependent,
            };
            if !row.present
                || slot.state != State::Current
                || !field.stored
                || !has_place
                || elsewhere
                || company.is_some() && slot.loaded
                // What the database said once. Its table can be the one of a model,
                // which has other rows since.
                || field.relation.is_some() && slot.loaded
                || LOG.contains(&name)
            {
                continue;
            }
            let value = slot.present.then(|| slot.value.clone());
            let known = kept.and_then(|kept| kept.get(name));
            if !known.is_some_and(|known| same(known.as_ref(), value.as_ref())) {
                out.push((name.to_owned(), value));
            }
        }
        Ok(out)
    }

    /// Insert a new record with what it was given.
    pub(super) fn insert(&self, ctx: &Ctx, live: &Live, model: &str, id: i64) -> R<()> {
        self.store_row(ctx, live, model, id, true)?;
        // Nothing led to it before.
        let lists = self.0.registry.fields(model).map(|(_, field)| field);
        for list in lists.filter(|field| field.kind == "one2many") {
            live.see(model, id, &list.name);
            let place = (list.comodel.clone(), id, list.inverse_name.clone());
            live.whole.borrow_mut().insert(place);
        }
        Ok(())
    }

    /// What the database is known to have of a many2many gains or loses one
    /// record: the other side writes that row, and this side has nothing to
    /// add to it. Whatever else this side still has to write stays so.
    pub(super) fn in_step(&self, model: &str, id: i64, name: &str, other: i64, linked: bool) {
        let Some(live) = self.live() else {
            return;
        };
        let mut kept = live.kept.borrow_mut();
        let kept = kept.get_mut(model).and_then(|kept| kept.get_mut(id));
        if let Some(Some(Value::Records(known))) = kept.and_then(|kept| kept.into_value(name)) {
            let mut ids: Vec<i64> = known.ids.iter().copied().filter(|i| *i != other).collect();
            if linked {
                ids.push(other);
            }
            *known = Rc::new(Records {
                model: Rc::clone(&known.model),
                ids: ids.into(),
                env: Rc::clone(&known.env),
                place: ruff_python_polyfill::codebook::Place::default(),
            });
        }
    }

    /// Insert or update one row and its many2many rows.
    fn store_row(&self, ctx: &Ctx, live: &Live, model: &str, id: i64, new: bool) -> R<()> {
        let table = self.0.registry.table(model);
        let (mut row, mut relations) = (Map::new(), Vec::new());
        let mut of_companies: BTreeMap<&str, Map<String, Json>> = BTreeMap::new();
        let mut of_languages: BTreeMap<&str, Map<String, Json>> = BTreeMap::new();
        let unwritten = self.unwritten(live, model, id)?;
        for (name, value) in &unwritten {
            if let Some((of, company)) = name.split_once('@') {
                let value = value.as_ref().unwrap_or(&Value::None);
                let field = self.known(model, of)?;
                let value = self.encode(ctx, model, id, field, value)?;
                let all = match field.company_dependent {
                    true => of_companies.entry(of).or_default(),
                    false => of_languages.entry(of).or_default(),
                };
                all.insert(company.to_owned(), value);
                continue;
            }
            let field = self.known(model, name)?;
            if NOT_READ.contains(&field.kind.as_str()) {
                let none = match value {
                    Some(value) if field.kind == "properties" => !ops::truth(value)?,
                    _ => false,
                };
                let written = of_bytes(field, value.as_ref().filter(|_| !none));
                let written =
                    written.ok_or_else(|| Exc::not_lowered(format!("writing {model}.{name}")))?;
                row.insert(name.clone(), written);
                continue;
            }
            if let Some(relation) = &field.relation {
                relations.push((relation, name, value));
                continue;
            }
            let value = match value {
                Some(value) => self.encode(ctx, model, id, field, value)?,
                None => Json::Null,
            };
            let translated = live
                .columns(model)?
                .and_then(|columns| columns.get(name))
                .is_some_and(|kind| kind == "jsonb")
                && field.kind != "json";
            let value = match value {
                Json::String(text) if translated && new => {
                    let own = self.other_language(field, &self.env());
                    let all = ["en_US"].into_iter().chain(own.as_deref());
                    let all = all.map(|language| (language.to_owned(), text.clone().into()));
                    Json::Object(all.collect())
                }
                text @ Json::String(_) if translated => {
                    let all = of_languages.entry(name).or_default();
                    all.insert("en_US".to_owned(), text);
                    continue;
                }
                value => value,
            };
            row.insert(name.clone(), value);
        }
        for (name, new) in of_companies {
            let field = self.known(model, name)?;
            let all = self.of_companies(ctx, live, model, id, field, new)?;
            row.insert(name.to_owned(), all);
        }
        let mut in_english = Vec::new();
        for (name, new) in of_languages {
            let mut all = self.stored_texts(live, model, id, name)?;
            let text = new.values().next().cloned().unwrap_or_default();
            if all.is_empty() || !new.contains_key("en_US") && !Self::speaks_english(live)? {
                // What is known of it in English is no longer so.
                in_english.push((name.to_owned(), decode(self.known(model, name)?, &text)?));
                all.insert("en_US".to_owned(), text);
            }
            all.extend(new);
            row.insert(name.to_owned(), all.into());
        }
        // Whoever called `write` on it wrote it, and the session what it computed.
        // It stays noted until the row is written, for a write that fails and
        // is made again.
        let wrote = (model.to_owned(), id);
        let user = self.0.user;
        let changed = live.changed.borrow().contains(&wrote);
        let by = live.written.borrow().get(&wrote).copied();
        let by = by.or(changed.then_some(user));
        if new {
            row.insert("id".into(), id.into());
            row.insert("create_uid".into(), user.into());
            row.insert("write_uid".into(), user.into());
            let row = quoted(&Json::Object(row).to_string())?;
            live.write(&table, id, &format!(
                "INSERT INTO {table} SELECT (jsonb_populate_record(NULL::{table}, {row}::jsonb || jsonb_build_object('create_date', now() AT TIME ZONE 'UTC', 'write_date', now() AT TIME ZONE 'UTC'))).*"
            ))?;
        } else if let (true, Some(user)) = (row.is_empty(), by) {
            if live
                .columns(model)?
                .is_some_and(|c| c.contains_key("write_uid"))
            {
                live.write(&table, id, &format!(
                    "UPDATE {table} SET write_uid = {user}, write_date = now() AT TIME ZONE 'UTC' WHERE id = {id}"
                ))?;
            }
        } else if !row.is_empty() {
            let names: Vec<String> = row.keys().map(|name| format!("\"{name}\"")).collect();
            let names = names.join(", ");
            let row = quoted(&Json::Object(row).to_string())?;
            // What nobody wrote is written when it is not what the row has.
            let changed = match by {
                Some(_) => String::new(),
                None => format!(
                    " AND to_jsonb(t) IS DISTINCT FROM to_jsonb(jsonb_populate_record(t, {row}::jsonb))"
                ),
            };
            let user = by.unwrap_or(user);
            live.write(&table, id, &format!(
                "UPDATE {table} t SET ({names}, write_uid, write_date) =
                   (SELECT {names}, {user}::int, now() AT TIME ZONE 'UTC' FROM jsonb_populate_record(t, {row}::jsonb))
                  WHERE t.id = {id}{changed}"
            ))?;
        }
        // The row has who wrote it and when: what was read of them is no
        // longer so.
        if !new && by.is_some() {
            for name in ["write_uid", "write_date"] {
                self.forget(model, id, name);
            }
        }
        for ((relation, one, other), name, value) in relations {
            let new: BTreeSet<i64> = match value {
                Some(Value::Records(r)) => r.ids.iter().copied().collect(),
                _ => BTreeSet::new(),
            };
            let before = {
                let kept = live.kept.borrow();
                let kept = kept.get(model).and_then(|kept| kept.get(id));
                match kept.and_then(|kept| kept.get(name)) {
                    Some(Some(Value::Records(r))) => Some(r.ids.to_vec()),
                    Some(_) => Some(Vec::new()),
                    None => None,
                }
            };
            let sql = format!("SELECT {other} FROM {relation} WHERE {one} = {id}");
            let old: BTreeSet<i64> = match before {
                Some(ids) => ids.into_iter().collect(),
                None => ids_of(live.run(&sql)?)?.into_iter().collect(),
            };
            let gone: Vec<i64> = old.difference(&new).copied().collect();
            let added: Vec<i64> = new.difference(&old).copied().collect();
            if !gone.is_empty() {
                let gone = list(&gone);
                live.run(&format!(
                    "DELETE FROM {relation} WHERE {one} = {id} AND {other} = ANY({gone})"
                ))?;
            }
            if !added.is_empty() {
                let added = list(&added);
                live.run(&format!(
                    "INSERT INTO {relation} ({one}, {other}) SELECT {id}, unnest({added}) ON CONFLICT DO NOTHING"
                ))?;
            }
        }
        let mut kept = live.kept.borrow_mut();
        let mut kept = kept.table(model).or_insert_with(id, || ());
        for (name, value) in unwritten {
            kept.insert(&name, value);
        }
        for (name, value) in &in_english {
            kept.insert(name, value.clone());
        }
        for (name, value) in in_english {
            let slot = match value {
                Some(value) => Slot::of(self.0.registry.field(model, &name), value),
                None => Slot::null(),
            };
            self.put_slot(model, id, &name, slot);
        }
        live.written.borrow_mut().remove(&wrote);
        live.changed.borrow_mut().remove(&wrote);
        Ok(())
    }

    /// `Properties._compute`, where the record that defines the properties defines none:
    /// then there is no value. One with properties stays due, for [`Self::refuse_unknown`].
    fn without_properties(&self, ctx: &Ctx, env: &Rc<Env>) -> R<()> {
        for (model, id, name) in self.waiting(None, |_, f| f.kind == "properties") {
            let field = self.known(&model, &name)?;
            if !self.has_properties(ctx, &model, id, field, env)? {
                self.put(&model, id, &name, Value::None);
            }
        }
        Ok(())
    }

    /// Whether a record can have properties at all: what defines them has some.
    pub(super) fn has_properties(
        &self,
        ctx: &Ctx,
        model: &str,
        id: i64,
        field: &Field,
        env: &Rc<Env>,
    ) -> R<bool> {
        let sudo = Rc::new(Env {
            su: true,
            ..(**env).clone()
        });
        let of = |what: &str| field.own.get(what).and_then(|of| of.as_str());
        let (Some(record), Some(definition)) =
            (of("definition_record"), of("definition_record_field"))
        else {
            return Ok(true);
        };
        let Value::Records(of) = self.read(ctx, model, id, record, &sudo)? else {
            return Ok(false);
        };
        match of.ids.first() {
            Some(defining) => ops::truth(&self.read(ctx, &of.model, *defining, definition, &sudo)?),
            None => Ok(false),
        }
    }

    /// A column whose value is due and whose method is not compiled would keep a
    /// wrong one.
    pub(super) fn refuse_unknown(&self, ctx: &Ctx, env: &Rc<Env>) -> R<()> {
        let Some(live) = self.live() else {
            return Ok(());
        };
        self.without_properties(ctx, env)?;
        let unknown = self.waiting(None, |model, field| {
            field.related.is_empty()
                && !field.compute.is_empty()
                && !self.can_compute(ctx, model, &field.compute)
        });
        let mut missing = BTreeSet::new();
        for (model, _, name) in unknown {
            if live.columns(&model)?.is_some_and(|c| c.contains_key(&name)) {
                let method = &self.known(&model, &name)?.compute;
                missing.insert(format!("{model}.{name} by {method}"));
            }
        }
        if missing.is_empty() {
            return Ok(());
        }
        let missing: Vec<String> = missing.into_iter().collect();
        Err(Exc::not_lowered(format!(
            "computing {}",
            missing.join(", ")
        )))
    }

    /// Write what changed of one model, or of all.
    pub(super) fn write_rows(&self, ctx: &Ctx, only: Option<&str>) -> R<()> {
        let Some(live) = self.live() else {
            return Ok(());
        };
        let touched: Vec<(String, i64)> = {
            let touched = live.touched.borrow();
            let of = touched
                .iter()
                .filter(|(model, _)| only.is_none_or(|only| only == model));
            of.cloned().collect()
        };
        for (model, id) in touched {
            if live.columns(&model)?.is_some() {
                self.store_row(ctx, live, &model, id, false)?;
            }
            live.touched.borrow_mut().remove(&(model, id));
        }
        Ok(())
    }

    /// Whether one of these fields of a model waits to be written.
    pub(super) fn is_unwritten(&self, live: &Live, model: &str, names: &[Rc<str>]) -> R<bool> {
        let touched: Vec<i64> = {
            let touched = live.touched.borrow();
            let of = touched.iter().filter(|(m, _)| m == model);
            of.map(|(_, id)| *id).collect()
        };
        for id in touched {
            let unwritten = self.unwritten(live, model, id)?;
            // Of each company, when the field has a value for each.
            let of = |name: &str| name.split('@').next().map(str::to_owned);
            if unwritten
                .iter()
                .any(|(name, _)| names.iter().any(|n| of(name).as_deref() == Some(&**n)))
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Delete rows, and forget everything but what is still to be computed.
    pub(super) fn delete(
        &self,
        ctx: &Ctx,
        live: &Live,
        model: &str,
        ids: &[i64],
        env: &Rc<Env>,
    ) -> R<()> {
        let table = self.0.registry.table(model);
        live.run(&format!(
            "DELETE FROM {table} WHERE id = ANY({})",
            list(ids)
        ))?;
        self.invalidate(live)?;
        // What names a record without a foreign key goes with it.
        for (other, by) in [("ir.model.data", "model"), ("ir.attachment", "res_model")] {
            if live.columns(other)?.is_none() {
                continue;
            }
            let of = self.0.registry.table(other);
            let named = ids_of(live.run(&format!(
                "SELECT id FROM {of} WHERE {by} = {} AND res_id = ANY({})",
                quoted(model)?,
                list(ids)
            ))?)?;
            if !named.is_empty() {
                let env = Rc::new(Env {
                    su: true,
                    ..Env::clone(env)
                });
                let named = Value::records(other, named, env);
                ops::call_method(ctx, &named, "unlink", Args::new())?;
            }
        }
        Ok(())
    }

    /// Read fields of records from the database again, of all records known
    /// without ids. What is still to be computed stays so.
    pub(super) fn renew(
        &self,
        live: &Live,
        model: &str,
        ids: Option<&[i64]>,
        names: Option<&[Rc<str>]>,
    ) -> R<()> {
        let mut again = Vec::new();
        if let Some(rows) = self.0.rows.borrow_mut().get_mut(model) {
            rows.each(1.., |id, mut row| {
                if !row.present || ids.is_some_and(|ids| !ids.contains(&id)) {
                    return;
                }
                // Of a new record, also what it was not given.
                let created = row.created;
                let fields = self.0.registry.fields(model).filter(|(name, field)| {
                    created
                        && field.stored
                        && field.compute.is_empty()
                        && field.related.is_empty()
                        && names.is_none_or(|names| names.iter().any(|n| **n == **name))
                });
                for (name, _) in fields {
                    row.or_insert_with(name, Slot::null);
                }
                let mut any = false;
                row.each(|name, slot| {
                    // Of each company, when the field has a value for each.
                    let name = name.split_once('@').map_or(name, |(name, _)| name);
                    if slot.state == State::Current
                        && names.is_none_or(|names| names.iter().any(|n| **n == *name))
                    {
                        slot.clear();
                        any = true;
                    }
                });
                if any {
                    again.push(id);
                }
            });
        }
        live.seen.borrow_mut().retain(|(of, id, list)| {
            of != model
                || ids.is_some_and(|ids| !ids.contains(id))
                || names.is_some_and(|names| !names.iter().any(|n| **n == *list))
        });
        live.hidden.borrow_mut().retain(|(of, id, list), _| {
            of != model
                || ids.is_some_and(|ids| !ids.contains(id))
                || names.is_some_and(|names| !names.iter().any(|n| **n == *list))
        });
        live.whole.borrow_mut().retain(|(lines, owner, by)| {
            let mut lists = self.0.registry.backwards(lines, by);
            !lists.any(|(of, list)| {
                of == model
                    && ids.is_none_or(|ids| ids.contains(owner))
                    && names.is_none_or(|names| names.iter().any(|n| **n == *list))
            })
        });
        if let (Some(ids), Some(names)) = (ids, names) {
            let anew = (model.to_owned(), ids.to_vec(), names.to_vec());
            live.anew.borrow_mut().push(anew);
        }
        self.fetch(live, model, &again)
    }

    /// A statement changed a table: read once more what was read again from there only
    /// because it was to be forgotten, and that nobody has given another value since.
    fn read_anew(&self, live: &Live, table: &str) -> R<()> {
        let is = |(model, ..): &mut Anew| live.models.get(model).is_some_and(|t| t == table);
        let mut anew = live.anew.borrow_mut();
        let of_table: Vec<Anew> = anew.extract_if(.., is).collect();
        drop(anew);
        // All of it is forgotten first: what one reads is known to the next one, and a value
        // from before would look like one that somebody gave.
        for (model, ids, names) in &of_table {
            let kept = live.kept.borrow();
            let mut rows = self.0.rows.borrow_mut();
            let (Some(kept), Some(rows)) = (kept.get(model), rows.get_mut(model)) else {
                continue;
            };
            rows.each(1.., |id, mut row| {
                let Some(kept) = kept.get(id).filter(|_| ids.contains(&id)) else {
                    return;
                };
                row.each(|name, slot| {
                    let named = names.iter().any(|n| **n == *name);
                    let value = slot.present.then_some(&slot.value);
                    let known = kept.get(name);
                    if named
                        && slot.state == State::Current
                        && known.is_some_and(|known| same(known.as_ref(), value))
                    {
                        slot.clear();
                    }
                });
            });
        }
        for (model, ids, _) in &of_table {
            self.fetch(live, model, ids)?;
        }
        Ok(())
    }

    /// Forget what the database knows, less what is still to be computed.
    pub(super) fn invalidate(&self, live: &Live) -> R<()> {
        let mut waiting: BTreeMap<String, Vec<i64>> = BTreeMap::new();
        self.0.rows.borrow_mut().each(|model, rows| {
            let mut gone = Vec::new();
            rows.each(1.., |id, mut row| {
                if !row.present {
                    return;
                }
                for (name, field) in self.0.registry.fields(model) {
                    let due = row.created
                        && field.stored
                        && !(field.compute.is_empty() && field.related.is_empty())
                        && row.as_ref().slot(name).is_none();
                    if due {
                        let slot = Slot {
                            state: State::Due,
                            ..Slot::null()
                        };
                        row.insert(name, slot);
                    }
                }
                row.created = false;
                let waits = row.retain(|name, slot| {
                    let field = self.0.registry.field(model, name);
                    slot.stale() && field.is_some_and(|f| f.stored)
                });
                if row.made || waits {
                    waiting.entry(model.to_owned()).or_default().push(id);
                } else {
                    gone.push(id);
                }
            });
            gone.into_iter().for_each(|id| rows.remove(id));
        });
        live.kept.borrow_mut().clear();
        live.whole.borrow_mut().clear();
        live.seen.borrow_mut().clear();
        live.hidden.borrow_mut().clear();
        // A deletion may have taken others with it.
        for (model, ids) in waiting {
            if live.columns(&model)?.is_none() {
                continue;
            }
            let table = self.0.registry.table(&model);
            let sql = format!("SELECT id FROM {table} WHERE id = ANY({})", list(&ids));
            let there: BTreeSet<i64> = ids_of(live.run(&sql)?)?.into_iter().collect();
            if let Some(rows) = self.0.rows.borrow_mut().get_mut(&model) {
                for id in ids.iter().filter(|id| !there.contains(id)) {
                    if let Some(mut row) = rows.get_mut(*id) {
                        row.clear();
                    }
                }
            }
        }
        Ok(())
    }

    // ── searching ─────────────────────────────────────────────────────────

    /// `env.cr.execute(sql, parameters)`.
    pub(super) fn execute(&self, live: &Live, sql: &str, parameters: &Value) -> R<Rows> {
        let rows = live.run(&bound(sql, parameters)?)?;
        let mut words = sql.split_whitespace();
        let changes = words
            .next()
            .is_some_and(|w| w.eq_ignore_ascii_case("UPDATE"));
        if let Some(table) = words.next().filter(|_| changes) {
            self.read_anew(live, table.trim_matches('"'))?;
        }
        Ok(rows)
    }
}
