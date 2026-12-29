//! The hot tier: Odoo's tables in the lanes, in front of PostgreSQL.
//!
//! ```text
//! od-orm ── rows, ids ──► lanes ── what they do not hold ──► PostgreSQL
//!        ── writes ──► noted here, and made there
//! ```
//!
//! PostgreSQL is the cold tier: every write goes there, in the transaction of
//! the session, and so does each question that no lane answers. A row of the
//! lanes is an answer as long as it is what the transaction sees. So
//!
//! - the lanes hold what a snapshot saw, and are read again where the next
//!   session has another one ([`Hot::begin`]);
//! - a row that a session writes is no answer any more, and a statement that
//!   says not which rows it writes makes none of its table one;
//! - a table that a foreign key changes along with another one counts as
//!   written with it.
//!
//! What a session wrote is not put into the lanes: its rows are asked of
//! PostgreSQL until the table is read again.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard};

use od_orm::database::{Database, Failure, NearRow, Rows};
use postgres::Transaction;
use serde_json::Value as Json;

use crate::{ident, models, rows, table_of, Error, Lanes, Op, Resident, Slag, Test};

/// So many rows of a table are asked of PostgreSQL before it is read again.
const ASIDE: usize = 64;

/// The rows of a table that are no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Written {
    Rows(BTreeSet<i64>),
    All,
}

impl Default for Written {
    fn default() -> Self {
        Self::Rows(BTreeSet::new())
    }
}

impl Written {
    fn has(&self, id: i64) -> bool {
        match self {
            Self::Rows(ids) => ids.contains(&id),
            Self::All => true,
        }
    }

    fn add(&mut self, other: &Self) {
        match (&mut *self, other) {
            (Self::Rows(ids), Self::Rows(more)) => ids.extend(more),
            _ => *self = Self::All,
        }
    }
}

struct Placed {
    /// One for each graph that the table has.
    parts: Vec<Resident>,
    /// The id at each position.
    ids: Vec<i64>,
}

impl Placed {
    /// Where a column is: its part, and its place there.
    fn at(&self, name: &str) -> Option<(usize, usize)> {
        let in_part = |part: &Resident| part.columns.iter().position(|c| c.name == name);
        let mut parts = self.parts.iter().enumerate();
        parts.find_map(|(n, part)| Some((n, in_part(part)?)))
    }
}

/// What was answered here, and what was not.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// Questions that the lanes answered.
    pub near: u64,
    /// Of these, compared with PostgreSQL.
    pub compared: u64,
    /// Statements that PostgreSQL ran.
    pub far: u64,
    /// Tables that were read into lanes.
    pub read: u64,
}

/// The tables in the lanes and what is known of them.
#[derive(Default)]
pub struct Hot {
    tables: BTreeMap<String, Placed>,
    /// What earlier sessions wrote since the tables were read.
    before: BTreeMap<String, Written>,
    /// What this session wrote.
    now: BTreeMap<String, Written>,
    /// The tables that a deletion in a table changes too, by foreign keys.
    follow: BTreeMap<String, BTreeSet<String>>,
    /// What the transactions saw, as PostgreSQL names it.
    snapshot: Option<String>,
    /// Whether each answer is compared with PostgreSQL's.
    compare: bool,
    pub counts: Counts,
    pub slag: Vec<Slag>,
}

impl Hot {
    /// `compare` asks PostgreSQL for each answer of the lanes too, and fails
    /// where it says something else.
    #[must_use]
    pub fn new(compare: bool) -> Self {
        Self {
            compare,
            ..Self::default()
        }
    }

    /// Begin a session, whose transaction is `REPEATABLE READ`: reads what the
    /// lanes do not have as this transaction sees it.
    pub fn begin(&mut self, tx: &mut Transaction<'_>) -> Result<(), Error> {
        self.now.clear();
        let snapshot = rows(tx, "SELECT pg_current_snapshot()::text")?;
        let snapshot = snapshot.into_iter().flatten().flatten().next();
        if self.snapshot.is_none() || self.snapshot != snapshot {
            // Somebody else wrote, or nobody read yet.
            self.tables.clear();
            self.before.clear();
            self.slag.clear();
            self.follow = follow(tx)?;
        }
        self.snapshot = snapshot;
        let again = |(table, written): (&String, &Written)| match written {
            Written::Rows(ids) if ids.len() <= ASIDE => None,
            _ => Some(table.clone()),
        };
        let again: Vec<String> = self.before.iter().filter_map(again).collect();
        for table in again {
            self.tables.remove(&table);
            self.before.remove(&table);
        }
        let missing = |model: &&str| {
            let table = table_of(model);
            !self.tables.contains_key(&table)
        };
        let missing: Vec<&str> = models().filter(missing).collect();
        let known: Vec<&str> = self.slag.iter().map(Slag::model).collect();
        let missing: Vec<&str> = missing.into_iter().filter(|m| !known.contains(m)).collect();
        let lanes = Lanes::read(tx, &missing)?;
        for slag in lanes.slag {
            if !matches!(slag, Slag::HeldAsText { .. }) && !self.slag.contains(&slag) {
                self.slag.push(slag);
            }
        }
        for resident in lanes.residents {
            let table = table_of(&resident.model);
            if let Some(placed) = self.tables.get_mut(&table) {
                placed.parts.push(resident);
                continue;
            }
            let sql = format!("SELECT id FROM {} ORDER BY id", ident(&table));
            let ids = rows(tx, &sql)?.into_iter().flatten().flatten();
            let ids: Vec<i64> = ids.filter_map(|id| id.parse().ok()).collect();
            self.counts.read += 1;
            let parts = vec![resident];
            self.tables.insert(table, Placed { parts, ids });
        }
        Ok(())
    }

    /// The session's transaction is committed, and `tx` is one that began right
    /// after it: what was written stays so for those that follow.
    pub fn committed(&mut self, tx: &mut Transaction<'_>) -> Result<(), Error> {
        for (table, written) in std::mem::take(&mut self.now) {
            self.before.entry(table).or_default().add(&written);
        }
        let snapshot = rows(tx, "SELECT pg_current_snapshot()::text")?;
        self.snapshot = snapshot.into_iter().flatten().flatten().next();
        Ok(())
    }

    /// The session's transaction was taken back, and `tx` is one that began
    /// right after it.
    pub fn taken_back(&mut self, tx: &mut Transaction<'_>) -> Result<(), Error> {
        self.now.clear();
        self.committed(tx)
    }

    /// The table with nothing written of it, as far as `asked` goes.
    fn table(&self, table: &str, asked: impl Fn(&Written) -> bool) -> Option<&Placed> {
        let written = [self.before.get(table), self.now.get(table)];
        if written.into_iter().flatten().any(asked) {
            return None;
        }
        self.tables.get(table)
    }

    fn rows(&self, table: &str, ids: &[i64], columns: &[&str]) -> Option<Vec<NearRow>> {
        let placed = self.table(table, |written| ids.iter().any(|id| written.has(*id)))?;
        let at = |name: &&str| placed.at(name);
        let at: Vec<(usize, usize)> = columns.iter().map(at).collect::<Option<_>>()?;
        let there = |id: &&i64| placed.ids.binary_search(id).is_ok();
        let ids: BTreeSet<i64> = ids.iter().filter(there).copied().collect();
        let keys: Option<Vec<u64>> = ids.iter().map(|id| u64::try_from(*id).ok()).collect();
        let keys = keys?;
        let needed: BTreeSet<usize> = at.iter().map(|(part, _)| *part).collect();
        let read = |(n, part): (usize, &Resident)| match needed.contains(&n) {
            true => Some(part.table.rows_for_keys(&keys).ok()?.rows),
            false => Some(Vec::new()),
        };
        let texts: Vec<_> = placed
            .parts
            .iter()
            .enumerate()
            .map(read)
            .collect::<Option<_>>()?;
        let row = |(n, id): (usize, i64)| {
            let cell = |(part, at): &(usize, usize)| {
                let ty = &placed.parts[*part].columns[*at].ty;
                as_json(ty, texts[*part][n][*at].as_deref())
            };
            Some((id, at.iter().map(cell).collect::<Option<Vec<Json>>>()?))
        };
        ids.into_iter().enumerate().map(row).collect()
    }

    fn ids(&self, table: &str, column: &str, owner: i64) -> Option<Vec<i64>> {
        // A row that was written may lead elsewhere now.
        let any = |written: &Written| *written != Written::default();
        let placed = self.table(table, any)?;
        let test = Test::Is(column.to_owned(), Op::Eq, owner.to_string());
        let (part, _) = placed.at(column)?;
        let kept = placed.parts[part].keep(&test).ok()?;
        let is_kept = |at: usize| {
            kept.get(at / 64)
                .is_some_and(|word| word >> (at % 64) & 1 == 1)
        };
        let ids = placed.ids.iter().enumerate();
        Some(
            ids.filter(|(at, _)| is_kept(*at))
                .map(|(_, id)| *id)
                .collect(),
        )
    }

    fn write(&mut self, table: &str, written: &Written) {
        self.now.entry(table.to_owned()).or_default().add(written);
    }

    /// A statement that says itself what it does.
    fn note(&mut self, sql: &str) {
        match writes(sql) {
            Writes::Nothing => {}
            Writes::Table { name, deletes } => {
                self.write(&name, &Written::All);
                if deletes {
                    for table in self.follow.get(&name).cloned().unwrap_or_default() {
                        self.write(&table, &Written::All);
                    }
                }
            }
            Writes::Any => {
                let all: Vec<String> = self.tables.keys().cloned().collect();
                for table in all {
                    self.write(&table, &Written::All);
                }
            }
        }
    }
}

/// Which tables a deletion in each table changes: those that a foreign key
/// deletes from or sets to NULL, and what follows from that.
fn follow(tx: &mut Transaction<'_>) -> Result<BTreeMap<String, BTreeSet<String>>, Error> {
    let found = rows(
        tx,
        "SELECT c.confrelid::regclass::text, c.conrelid::regclass::text, c.confdeltype::text
           FROM pg_constraint c WHERE c.contype = 'f' AND c.confdeltype IN ('c', 'n', 'd')",
    )?;
    let mut direct: BTreeMap<String, Vec<(String, bool)>> = BTreeMap::new();
    for row in found {
        if let [Some(of), Some(changed), Some(how)] = &*row {
            let of = direct.entry(of.clone()).or_default();
            of.push((changed.clone(), how == "c"));
        }
    }
    let all = direct.keys().map(|table| {
        let (mut seen, mut open) = (BTreeSet::new(), vec![table]);
        let mut deleted = BTreeSet::from([table]);
        while let Some(at) = open.pop() {
            for (changed, deletes) in direct.get(at).into_iter().flatten() {
                seen.insert(changed.clone());
                if *deletes && deleted.insert(changed) {
                    open.push(changed);
                }
            }
        }
        (table.clone(), seen)
    });
    Ok(all.collect())
}

#[derive(Debug, PartialEq, Eq)]
enum Writes {
    Nothing,
    Table { name: String, deletes: bool },
    Any,
}

/// What a statement writes. One that is not understood may write anything.
fn writes(sql: &str) -> Writes {
    let mut words = sql
        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '"' || c == '.'))
        .filter(|word| !word.is_empty());
    let is = |word: &str, of: &[&str]| of.iter().any(|known| word.eq_ignore_ascii_case(known));
    let first = words.next().unwrap_or_default().to_owned();
    let named = |word: Option<&str>| word.map(|word| word.trim_matches('"').to_owned());
    let (name, deletes) = if is(&first, &["UPDATE"]) {
        (named(words.next().filter(|w| !is(w, &["ONLY"]))), false)
    } else if is(&first, &["INSERT", "DELETE"]) {
        let _ = words.next();
        let deletes = is(&first, &["DELETE"]);
        (named(words.next().filter(|w| !is(w, &["ONLY"]))), deletes)
    } else {
        let changes = [
            "INSERT", "UPDATE", "DELETE", "MERGE", "TRUNCATE", "COPY", "CALL", "DO",
        ];
        // `SELECT ... FOR UPDATE` only locks.
        let mut before = first.clone();
        let mut any = is(&first, &changes);
        for word in words {
            let locks = is(word, &["UPDATE"]) && is(&before, &["FOR", "KEY"]);
            any |= is(word, &changes) && !locks;
            word.clone_into(&mut before);
        }
        return if any { Writes::Any } else { Writes::Nothing };
    };
    // Another write may be in it.
    match name {
        Some(name) if !sql.trim_start().to_ascii_uppercase().contains("WITH ") => {
            Writes::Table { name, deletes }
        }
        _ => Writes::Any,
    }
}

/// A cell as `row_to_json` has it, from the text that PostgreSQL prints.
/// `None`: for a type that is not known here.
fn as_json(ty: &str, text: Option<&str>) -> Option<Json> {
    let Some(text) = text else {
        return Some(Json::Null);
    };
    let kind = ty.split('(').next().unwrap_or(ty).trim_end();
    Some(match kind {
        "boolean" => Json::Bool(text == "t"),
        "smallint" | "integer" | "bigint" | "numeric" | "real" | "double precision" => {
            // `NaN` and the infinities are strings there.
            serde_json::from_str(text).unwrap_or_else(|_| Json::String(text.to_owned()))
        }
        "character varying" | "text" | "date" => Json::String(text.to_owned()),
        "timestamp" | "timestamp without time zone" if !ty.contains("with time zone") => {
            Json::String(text.replacen(' ', "T", 1))
        }
        "json" | "jsonb" => serde_json::from_str(text).ok()?,
        _ => return None,
    })
}

/// The hot tier in front of a database, for the length of a session.
pub struct Tiers {
    hot: Arc<Mutex<Hot>>,
    cold: Rc<dyn Database>,
}

impl Tiers {
    #[must_use]
    pub fn new(hot: Arc<Mutex<Hot>>, cold: Rc<dyn Database>) -> Self {
        Self { hot, cold }
    }

    fn hot(&self) -> Result<MutexGuard<'_, Hot>, Failure> {
        self.hot.lock().map_err(|e| Failure {
            state: String::new(),
            message: e.to_string(),
        })
    }

    /// Fails where PostgreSQL says something else than the lanes did.
    fn compared<T: PartialEq + std::fmt::Debug>(
        &self,
        what: &str,
        near: &T,
        sql: &str,
        read: impl Fn(Rows) -> Option<T>,
    ) -> Result<(), Failure> {
        if !self.hot()?.compare {
            return Ok(());
        }
        let far = read(self.cold.query(sql)?);
        self.hot()?.counts.compared += 1;
        if far.as_ref() == Some(near) {
            return Ok(());
        }
        Err(Failure {
            state: String::new(),
            message: format!("the lanes have {near:?} of {what}, and PostgreSQL {far:?}"),
        })
    }
}

fn numbers(ids: &[i64]) -> String {
    let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
    ids.join(",")
}

impl Database for Tiers {
    fn query(&self, sql: &str) -> Result<Rows, Failure> {
        let mut hot = self.hot()?;
        hot.note(sql);
        hot.counts.far += 1;
        drop(hot);
        self.cold.query(sql)
    }

    fn write(&self, table: &str, ids: &[i64], sql: &str) -> Result<Rows, Failure> {
        let mut hot = self.hot()?;
        hot.write(table, &Written::Rows(ids.iter().copied().collect()));
        hot.counts.far += 1;
        drop(hot);
        self.cold.query(sql)
    }

    fn near_rows(
        &self,
        table: &str,
        ids: &[i64],
        columns: &[&str],
    ) -> Result<Option<Vec<NearRow>>, Failure> {
        let Some(found) = self.hot()?.rows(table, ids, columns) else {
            return Ok(None);
        };
        self.hot()?.counts.near += 1;
        let names: Vec<String> = columns.iter().map(|name| ident(name)).collect();
        let sql = format!(
            "SELECT row_to_json(q) FROM (SELECT id AS \"?id\"{} FROM {} WHERE id = ANY('{{{}}}'::int[]) ORDER BY id) q",
            names.iter().map(|name| format!(", {name}")).collect::<String>(),
            ident(table),
            numbers(ids)
        );
        let read = |rows: Rows| {
            let row = |cells: Vec<od_orm::database::Cell>| match &*cells {
                [od_orm::database::Cell::Json(row)] => {
                    let cells = columns.iter().map(|name| row.get(name).cloned());
                    Some((row["?id"].as_i64()?, cells.collect::<Option<Vec<_>>>()?))
                }
                _ => None,
            };
            rows.rows.into_iter().map(row).collect()
        };
        self.compared(table, &found, &sql, read)?;
        Ok(Some(found))
    }

    fn near_ids(&self, table: &str, column: &str, owner: i64) -> Result<Option<Vec<i64>>, Failure> {
        let Some(found) = self.hot()?.ids(table, column, owner) else {
            return Ok(None);
        };
        self.hot()?.counts.near += 1;
        let (from, by) = (ident(table), ident(column));
        let sql = format!("SELECT id FROM {from} WHERE {by} = {owner} ORDER BY id");
        let read = |rows: Rows| {
            let id = |cells: Vec<od_orm::database::Cell>| match &*cells {
                [od_orm::database::Cell::Int(id)] => Some(*id),
                _ => None,
            };
            rows.rows.into_iter().map(id).collect()
        };
        self.compared(&format!("{table}.{column}"), &found, &sql, read)?;
        Ok(Some(found))
    }

    fn file(&self, name: &str) -> Result<Option<String>, Failure> {
        self.cold.file(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_statement_writes() {
        let table = |name: &str, deletes| Writes::Table {
            name: name.to_owned(),
            deletes,
        };
        for (sql, said) in [
            ("SELECT id FROM account_move", Writes::Nothing),
            ("SELECT id FROM account_move FOR UPDATE", Writes::Nothing),
            ("SELECT 1 FROM t FOR NO KEY UPDATE NOWAIT", Writes::Nothing),
            ("SAVEPOINT od_orm", Writes::Nothing),
            (
                "UPDATE account_move t SET x = 1",
                table("account_move", false),
            ),
            (
                "\n UPDATE \"account_move\" SET x = 1",
                table("account_move", false),
            ),
            ("INSERT INTO r (a, b) SELECT 1, 2", table("r", false)),
            (
                "DELETE FROM account_move WHERE id = 1",
                table("account_move", true),
            ),
            ("DELETE FROM ONLY account_move", Writes::Any),
            (
                "WITH a AS (DELETE FROM t RETURNING id) SELECT * FROM a",
                Writes::Any,
            ),
            ("WITH a AS (SELECT 1) UPDATE t SET x = 1", Writes::Any),
            (
                "INSERT INTO t WITH a AS (DELETE FROM u RETURNING *) SELECT * FROM a",
                Writes::Any,
            ),
            ("TRUNCATE t", Writes::Any),
        ] {
            assert_eq!(writes(sql), said, "{sql}");
        }
    }

    /// As `SELECT row_to_json(q)` has them.
    #[test]
    fn a_cell_as_json_has_it() {
        for (ty, text, json) in [
            ("boolean", Some("t"), "true"),
            ("integer", Some("-7"), "-7"),
            ("numeric", Some("12.50"), "12.50"),
            ("numeric(16,2)", Some("0.10"), "0.10"),
            ("numeric", Some("NaN"), "\"NaN\""),
            ("double precision", Some("1e+20"), "1e+20"),
            ("character varying(64)", Some("5"), "\"5\""),
            ("date", Some("2024-01-31"), "\"2024-01-31\""),
            (
                "timestamp without time zone",
                Some("2024-01-31 10:00:00.5"),
                "\"2024-01-31T10:00:00.5\"",
            ),
            ("jsonb", Some("{\"en_US\": \"a\"}"), "{\"en_US\":\"a\"}"),
            ("text", None, "null"),
        ] {
            let json: Json = serde_json::from_str(json).unwrap();
            assert_eq!(as_json(ty, text), Some(json), "{ty} {text:?}");
        }
        assert_eq!(as_json("timestamp with time zone", Some("x")), None);
        assert_eq!(as_json("integer[]", Some("{1}")), None);
    }

    #[test]
    fn what_was_written_adds_up() {
        let rows = |ids: &[i64]| Written::Rows(ids.iter().copied().collect());
        let mut written = rows(&[1]);
        written.add(&rows(&[3]));
        assert!(written.has(3) && !written.has(2));
        written.add(&Written::All);
        written.add(&rows(&[1]));
        assert!(written.has(2));
    }
}
