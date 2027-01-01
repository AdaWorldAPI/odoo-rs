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
//! - the lanes hold what a snapshot saw, and when somebody else committed anything since,
//!   PostgreSQL is asked once which tables are still so: the others are read again
//!   ([`Hot::begin`], [`Hot::committed`]);
//! - a row that a session writes is no answer any more, and a statement that
//!   says not which rows it writes makes none of its table one;
//! - a table is read into the lanes for the session after the first that asked for
//!   its rows, and one that nobody asks for never is;
//! - a table that a foreign key changes along with another one counts as
//!   written with it.
//!
//! What a session wrote is not put into the lanes: its rows are asked of
//! PostgreSQL until the table is read again.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard};

use od_orm::database::{Cell, Database, Failure, Links, Near, Rows};
use postgres::Transaction;
use serde_json::Value as Json;

use crate::kept::is_kept;
use crate::links::Joined;
use crate::search::{self, By, Search};
use crate::view::{Texts, View};
use crate::{ident, models, rows, table_of, Error, Lanes, Op, Resident, Slag, Test};

/// So many rows of a table are asked of PostgreSQL before it is read again.
const ASIDE: usize = 64;

/// The numbers of a transaction and of its open parts, each of which has a lock
/// on its number until it ends. One that was taken back wrote nothing.
const OWN: &str = "SELECT transactionid::text FROM pg_locks
  WHERE pid = pg_backend_pid() AND locktype = 'transactionid' AND mode = 'ExclusiveLock' AND granted";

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

/// The rank of each code of a column, if its texts have an order that is known.
type Ranks = Option<Arc<Vec<u32>>>;

struct Placed {
    /// One for each graph that the table has.
    parts: Vec<Resident>,
    /// The id at each position.
    ids: Vec<i64>,
    /// By part and column, the rank of each code in the order of its texts, where that is
    /// known. It is worked out when somebody sorts by the column first.
    ranks: RefCell<BTreeMap<(usize, usize), Ranks>>,
    /// The columns that were asked for together, where they are.
    views: RefCell<Vec<Arc<View>>>,
    /// By part and column, the text of each code that was read.
    texts: RefCell<BTreeMap<(usize, usize), Texts>>,
}

impl Placed {
    /// Where a column is: its part, and its place there.
    fn at(&self, name: &str) -> Option<(usize, usize)> {
        let in_part = |part: &Resident| part.columns.iter().position(|c| c.name == name);
        let mut parts = self.parts.iter().enumerate();
        parts.find_map(|(n, part)| Some((n, in_part(part)?)))
    }

    /// These columns, which are looked up once for as long as the table is as it is.
    fn view(&self, columns: &[&str]) -> Option<Arc<View>> {
        let mut views = self.views.borrow_mut();
        if let Some(view) = views.iter().find(|view| view.is_of(columns)) {
            return Some(Arc::clone(view));
        }
        let view = Arc::new(View::new(&self.parts, columns, |name| self.at(name))?);
        views.push(Arc::clone(&view));
        Some(view)
    }

    /// The cells of a view at these positions, column by column.
    fn read(&self, view: &View, at: &[usize], read: &mut dyn FnMut(usize, Near<'_>)) -> Option<()> {
        view.read(&self.parts, &mut self.texts.borrow_mut(), at, read)
    }

    /// The rows for which `test` is true, a bit for each. Where the columns are in more
    /// than one graph, each part of the test is asked of its own.
    fn mask(&self, test: &Test) -> Option<Vec<u64>> {
        if !test.has_constant() {
            let mut parts = self.parts.iter();
            if let Some(kept) = parts.find_map(|part| part.keep(test).ok()) {
                return Some(kept);
            }
        }
        let words = self.ids.len().div_ceil(64);
        let of = |tests: &[Test], from: u64, with: fn(u64, u64) -> u64| {
            let mut all = vec![from; words];
            for test in tests {
                let one = self.mask(test)?;
                for (word, other) in all.iter_mut().zip(one) {
                    *word = with(*word, other);
                }
            }
            Some(all)
        };
        match test {
            Test::All(tests) => of(tests, u64::MAX, |a, b| a & b),
            Test::Any(tests) => of(tests, 0, |a, b| a | b),
            // What it is not true for may be NULL, so it goes inwards, as it may with
            // three values too.
            Test::Not(test) => {
                let not = |tests: &[Test]| -> Vec<Test> {
                    let not = |test: &Test| Test::Not(Box::new(test.clone()));
                    tests.iter().map(not).collect()
                };
                match &**test {
                    Test::All(tests) => self.mask(&Test::Any(not(tests))),
                    Test::Any(tests) => self.mask(&Test::All(not(tests))),
                    Test::Not(test) => self.mask(test),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The positions of a mask, which ascend with the ids.
    fn positions(&self, mask: &[u64]) -> Vec<usize> {
        let (mut all, rows) = (Vec::new(), self.ids.len());
        for (word, at) in mask.iter().zip((0..rows).step_by(64)) {
            let mut bits = *word;
            while bits != 0 {
                all.push(at + bits.trailing_zeros() as usize);
                bits &= bits - 1;
            }
        }
        // The last word may have bits for rows that are not there.
        all.truncate(all.partition_point(|at| *at < rows));
        all
    }

    /// The ids at some positions in the order that is asked for, and of these the ones
    /// in `range`. `None` where the order is not known, or where it leaves open which
    /// rows these are.
    fn sorted(&self, mut at: Vec<usize>, by: &[By], range: Range<usize>) -> Option<Vec<i64>> {
        let range = range.start.min(at.len())..range.end.min(at.len());
        let ids = |at: &[usize]| Some(at.iter().map(|at| self.ids[*at]).collect());
        // The ids decide: what comes after them says nothing.
        let of_id = by.iter().position(|by| by.column == "id");
        let id_descends = of_id.map(|of_id| by[of_id].descends);
        let before = &by[..of_id.unwrap_or(by.len())];
        if at.len() < 2 || before.is_empty() {
            if at.len() > 1 && id_descends? {
                at.reverse();
            }
            return ids(&at[range]);
        }
        let mut columns = Vec::new();
        for by in before {
            let place = self.at(&by.column)?;
            let mut ranks = self.ranks.borrow_mut();
            let part = &self.parts[place.0];
            let ranks = ranks
                .entry(place)
                .or_insert_with(|| part.ranks(place.1).map(Arc::new));
            columns.push((by, part.placed(place.1, ranks.clone()?)?));
        }
        let key = |at: usize| -> Vec<(u8, i64)> {
            let one = |(by, column): &(&By, crate::question::Column<'_>)| match column.at(at) {
                None => (if by.nulls_first { 0 } else { 2 }, 0),
                Some(value) => (1, if by.descends { -value } else { value }),
            };
            columns.iter().map(one).collect()
        };
        let mut keyed: Vec<(Vec<(u8, i64)>, usize)> = at.iter().map(|at| (key(*at), *at)).collect();
        match id_descends {
            Some(true) => keyed.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1))),
            _ => keyed.sort_unstable(),
        }
        if id_descends.is_none() {
            // A row that is as good as one of these is not told from it.
            let last = range.end.min(keyed.len() - 1);
            let mut pairs = range.start.max(1)..=last;
            if !range.is_empty() && pairs.any(|at| keyed[at - 1].0 == keyed[at].0) {
                return None;
            }
        }
        at = keyed.into_iter().map(|(_, at)| at).collect();
        ids(&at[range])
    }
}

/// What was answered here, and what was not.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// Questions that the lanes answered.
    pub near: u64,
    /// Of these, searches: by a condition, in an order.
    pub searched: u64,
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
    /// The tables that join two others.
    pairs: BTreeMap<String, Joined>,
    /// The columns of those that were asked for.
    joins: RefCell<BTreeMap<String, [String; 2]>>,
    /// What was asked for and is not there: the next session begins with it. So only
    /// tables are read that somebody reads from.
    wanted: RefCell<BTreeSet<String>>,
    /// What earlier sessions wrote since the tables were read.
    before: BTreeMap<String, Written>,
    /// What this session wrote.
    now: BTreeMap<String, Written>,
    /// The tables that a deletion in a table changes too, by foreign keys.
    follow: BTreeMap<String, BTreeSet<String>>,
    /// What the transactions saw, as PostgreSQL names it.
    snapshot: Option<String>,
    /// What the transaction saw that everything in the lanes was compared with last.
    since: Option<String>,
    /// The numbers of the session's transaction and its parts.
    own: BTreeSet<String>,
    /// Whether each answer is compared with PostgreSQL's.
    compare: bool,
    pub counts: Counts,
    pub slag: Vec<Slag>,
}

/// How many tables it has, and what it answered: not what is in them.
impl std::fmt::Debug for Hot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut shown = f.debug_struct("Hot");
        shown.field("tables", &self.tables.len());
        shown.field("counts", &self.counts).finish_non_exhaustive()
    }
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

    /// The next session begins with this table, as if somebody had asked for it.
    pub fn wants(&self, table: &str) {
        self.wanted.borrow_mut().insert(table.to_owned());
    }

    /// Begin a session, whose transaction is `REPEATABLE READ`: reads what the
    /// lanes do not have as this transaction sees it.
    pub fn begin(&mut self, tx: &mut Transaction<'_>) -> Result<(), Error> {
        self.now.clear();
        self.own.clear();
        let snapshot = rows(tx, "SELECT pg_current_snapshot()::text")?;
        let snapshot = snapshot.into_iter().flatten().flatten().next();
        if self.snapshot.is_none() || self.snapshot != snapshot {
            // Somebody else wrote, or nobody read yet. If anything fails, nothing is kept.
            let (mut tables, mut pairs) = (
                std::mem::take(&mut self.tables),
                std::mem::take(&mut self.pairs),
            );
            self.before.clear();
            self.slag.clear();
            let same = match self.since.take() {
                Some(since) => {
                    let tables = tables.iter().map(|(table, of)| (&**table, of.ids.len()));
                    let pairs = pairs.iter().map(|(table, of)| (&**table, of.rows()));
                    unchanged(tx, &since, tables.chain(pairs))?
                }
                None => BTreeSet::new(),
            };
            if !same.contains(KEYS) {
                self.follow = follow(tx)?;
            }
            tables.retain(|table, _| same.contains(table));
            pairs.retain(|table, _| same.contains(table));
            (self.tables, self.pairs) = (tables, pairs);
            self.since.clone_from(&snapshot);
        }
        self.snapshot = snapshot;
        let again = |(table, written): (&String, &Written)| match written {
            Written::Rows(ids) if ids.len() <= ASIDE => None,
            _ => Some(table.clone()),
        };
        let again: Vec<String> = self.before.iter().filter_map(again).collect();
        for table in again {
            self.tables.remove(&table);
            self.pairs.remove(&table);
            self.before.remove(&table);
        }
        let missing = |model: &&str| {
            let table = table_of(model);
            // What is kept as answers has no use for lanes.
            self.wanted.borrow().contains(&table)
                && !self.tables.contains_key(&table)
                && !is_kept(&table)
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
            let placed = Placed {
                parts,
                ids,
                ranks: RefCell::default(),
                views: RefCell::default(),
                texts: RefCell::default(),
            };
            self.tables.insert(table, placed);
        }
        for (table, columns) in self.joins.borrow().iter() {
            if !self.pairs.contains_key(table) {
                let pairs = Joined::read(tx, table, columns)?;
                self.pairs.insert(table.clone(), pairs);
                self.counts.read += 1;
            }
        }
        Ok(())
    }

    /// The session's transaction, or a part of it, is about to end: which numbers
    /// they have. What a number that is not known here wrote is another's.
    pub fn ending(&mut self, tx: &mut Transaction<'_>) -> Result<(), Error> {
        self.own
            .extend(rows(tx, OWN)?.into_iter().flatten().flatten());
        Ok(())
    }

    /// The session's transaction is committed, and `tx` is one that began after
    /// it: what was written stays so for those that follow. Where somebody else
    /// committed anything since the session began, nothing of the lanes is kept.
    pub fn committed(&mut self, tx: &mut Transaction<'_>) -> Result<(), Error> {
        for (table, written) in std::mem::take(&mut self.now) {
            self.before.entry(table).or_default().add(&written);
        }
        let own = std::mem::take(&mut self.own);
        let Some(began) = self.snapshot.take() else {
            return Ok(());
        };
        let own: Vec<String> = own.iter().map(|xid| crate::literal(xid)).collect();
        let own = match own.is_empty() {
            true => "NULL".to_owned(),
            false => own.join(", "),
        };
        // Whoever is not done yet is in the new snapshot, which the next session's
        // is compared with.
        let sql = format!(
            "WITH began AS (SELECT {}::pg_snapshot AS s), now AS (SELECT pg_current_snapshot() AS s),
                  since AS (
                SELECT x::text::xid8 AS id FROM began, now,
                       generate_series(pg_snapshot_xmax(began.s)::text::bigint, pg_snapshot_xmax(now.s)::text::bigint - 1) x
                 UNION SELECT pg_snapshot_xip(s) FROM began)
             SELECT now.s::text, EXISTS (
                SELECT 1 FROM since WHERE (id::xid::text IN ({own})) IS NOT TRUE AND pg_xact_status(id) = 'committed')
               FROM now",
            crate::literal(&began)
        );
        let said = rows(tx, &sql)?;
        if let Some([Some(now), Some(others)]) = said.first().map(Vec::as_slice) {
            self.snapshot = (others == "f").then(|| now.clone());
        }
        Ok(())
    }

    /// The session's transaction was taken back, and `tx` is one that began
    /// after it.
    pub fn taken_back(&mut self, tx: &mut Transaction<'_>) -> Result<(), Error> {
        self.now.clear();
        self.own.clear();
        self.committed(tx)
    }

    /// The table with nothing written of it, as far as `asked` goes.
    fn table(&self, table: &str, asked: impl Fn(&Written) -> bool) -> Option<&Placed> {
        let written = [self.before.get(table), self.now.get(table)];
        if written.into_iter().flatten().any(asked) {
            return None;
        }
        let placed = self.tables.get(table);
        if placed.is_none() {
            self.wanted.borrow_mut().insert(table.to_owned());
        }
        placed
    }

    /// Gives `read` the cells of these columns, each with the place of its column, and says
    /// of which ids they are.
    fn read(
        &self,
        table: &str,
        ids: &[i64],
        columns: &[&str],
        read: &mut dyn FnMut(usize, Near<'_>),
    ) -> Option<Vec<i64>> {
        let placed = self.table(table, |written| ids.iter().any(|id| written.has(*id)))?;
        let view = placed.view(columns)?;
        let at = |id: &i64| Some((*id, placed.ids.binary_search(id).ok()?));
        let at: BTreeMap<i64, usize> = ids.iter().filter_map(at).collect();
        let (ids, at): (Vec<i64>, Vec<usize>) = at.into_iter().unzip();
        placed.read(&view, &at, read)?;
        Some(ids)
    }

    /// Which of these ids there are, in their order.
    fn there(&self, table: &str, ids: &[i64]) -> Option<Vec<i64>> {
        let placed = self.table(table, |written| ids.iter().any(|id| written.has(*id)))?;
        let there = |id: &&i64| placed.ids.binary_search(id).is_ok();
        let ids: BTreeSet<i64> = ids.iter().filter(there).copied().collect();
        Some(ids.into_iter().collect())
    }

    fn ids(&self, table: &str, column: &str, owner: i64) -> Option<Vec<i64>> {
        // A row that was written may lead elsewhere now.
        let any = |written: &Written| *written != Written::default();
        let placed = self.table(table, any)?;
        let test = Test::Is(column.to_owned(), Op::Eq, owner.to_string());
        let (part, _) = placed.at(column)?;
        let kept = placed.parts[part].keep(&test).ok()?;
        Some(
            placed
                .positions(&kept)
                .into_iter()
                .map(|at| placed.ids[at])
                .collect(),
        )
    }

    /// What a table of pairs leads to from each of `ids`.
    fn linked(&self, of: &Links<'_>, ids: &[i64]) -> Option<Vec<Vec<i64>>> {
        let written = [self.before.get(of.relation), self.now.get(of.relation)];
        let any = |written: &Written| *written != Written::default();
        if written.into_iter().flatten().any(any) {
            return None;
        }
        let Some(pairs) = self.pairs.get(of.relation) else {
            let columns = [of.one.to_owned(), of.other.to_owned()];
            let mut joins = self.joins.borrow_mut();
            joins.entry(of.relation.to_owned()).or_insert(columns);
            return None;
        };
        let list = |id: &i64| {
            let list = pairs.of(of.one, *id)?;
            // Their ids are their order where nothing else is.
            if list.len() < 2 || of.order.is_empty() {
                return Some(list);
            }
            let placed = self.table(of.to, |written| list.iter().any(|id| written.has(*id)))?;
            let at = list.iter().map(|id| placed.ids.binary_search(id).ok());
            let by = |(column, descends): &(&str, bool)| By {
                column: (*column).to_owned(),
                descends: *descends,
                nulls_first: *descends,
            };
            let last = By {
                column: "id".to_owned(),
                descends: false,
                nulls_first: false,
            };
            let by: Vec<By> = of.order.iter().map(by).chain([last]).collect();
            placed.sorted(at.collect::<Option<_>>()?, &by, 0..usize::MAX)
        };
        ids.iter().map(list).collect()
    }

    /// The rows that a search finds, in its order.
    fn found(&self, search: &Search) -> Option<Vec<i64>> {
        // A row that was written may be found now, or no longer.
        let any = |written: &Written| *written != Written::default();
        let placed = self.table(&search.table, any)?;
        for (column, ty) in &search.typed {
            let (part, at) = placed.at(column)?;
            if !placed.parts[part].columns[at].is_of(ty) {
                return None;
            }
        }
        let at = placed.positions(&placed.mask(&search.test)?);
        let end = search
            .limit
            .map_or(usize::MAX, |limit| search.offset.saturating_add(limit));
        placed.sorted(at, &search.by, search.offset..end)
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
                let all = self.tables.keys().chain(self.pairs.keys());
                let all: Vec<String> = all.cloned().collect();
                for table in all {
                    self.write(&table, &Written::All);
                }
            }
        }
    }
}

/// Where PostgreSQL has the foreign keys.
const KEYS: &str = "pg_constraint";

/// Which of these tables, and of [`KEYS`], are as the snapshot `since` saw them. Each comes
/// with how many rows it had. What was inserted or changed is a row with the number of a
/// transaction that may not have been done then, what was deleted is missing in their
/// count, and a column or a table that is new or different is such a row of the catalog.
fn unchanged<'a>(
    tx: &mut Transaction<'_>,
    since: &str,
    tables: impl Iterator<Item = (&'a str, usize)>,
) -> Result<BTreeSet<String>, Error> {
    // Every number below that of the oldest open transaction was done. One above it may be
    // that of a part of an open one, which a snapshot does not name. The numbers in rows
    // are the last 32 bits of those in a snapshot: an `age` that is wrong after two
    // thousand million transactions is one of a table that is read again.
    let old = |row: &str| format!("bool_or(age({row}.xmin) <= since.age) IS NOT TRUE");
    let mut sql = format!(
        "WITH since AS MATERIALIZED (
            SELECT age((pg_snapshot_xmin({}::pg_snapshot)::text::bigint % 4294967296)::text::xid) AS age)
         SELECT '{KEYS}', {} FROM {KEYS} k, since",
        crate::literal(since),
        old("k")
    );
    for (table, rows) in tables {
        let (name, table) = (crate::literal(table), ident(table));
        sql += &format!(
            " UNION ALL
         SELECT {name}, (SELECT count(*) = {rows} AND {} FROM {table} t, since)
            AND (SELECT {} FROM pg_attribute a, since WHERE a.attrelid = {of}::regclass)
            AND (SELECT {} FROM pg_class c, since WHERE c.oid = {of}::regclass)",
            old("t"),
            old("a"),
            old("c"),
            of = crate::literal(&table)
        );
    }
    let said = rows(tx, &sql)?.into_iter();
    let same = said.filter_map(|row| match <[_; 2]>::try_from(row) {
        Ok([Some(table), Some(same)]) if same == "t" => Some(table),
        _ => None,
    });
    Ok(same.collect())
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
pub(crate) enum Writes {
    Nothing,
    Table { name: String, deletes: bool },
    Any,
}

/// What a statement writes. One that is not understood may write anything.
pub(crate) fn writes(sql: &str) -> Writes {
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

/// The table and the ids of a search for nothing but ids, as Odoo writes it:
/// `SELECT "t"."id" FROM "t" WHERE "t"."id" IN (1, 2) ORDER BY "t"."id"`.
/// Any other statement is none.
fn asks_for_ids(sql: &str) -> Option<(&str, Vec<i64>)> {
    let (table, rest) = sql.strip_prefix("SELECT \"")?.split_once('"')?;
    let id = format!("\"{table}\".\"id\"");
    let rest = rest.strip_prefix(".\"id\" FROM ")?;
    let rest = rest.strip_prefix(&format!("\"{table}\" WHERE {id} IN ("))?;
    let (ids, rest) = rest.split_once(')')?;
    if rest.trim_end() != format!(" ORDER BY {id}") {
        return None;
    }
    let ids = ids.split(',').map(|n| n.trim().parse().ok());
    Some((table, ids.collect::<Option<_>>()?))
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

    /// The ids that a statement asked for, from the lanes.
    fn answered(&self, table: &str, found: Vec<i64>, sql: &str) -> Result<Rows, Failure> {
        self.hot()?.counts.near += 1;
        self.compared(table, &found, sql, ids_of)?;
        let names = found.first().map(|_| "id".to_owned());
        Ok(Rows {
            names: names.into_iter().collect(),
            rows: found.into_iter().map(|id| vec![Cell::Int(id)]).collect(),
        })
    }
}

fn numbers(ids: &[i64]) -> String {
    let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
    ids.join(",")
}

fn ids_of(rows: Rows) -> Option<Vec<i64>> {
    let id = |cells: Vec<Cell>| match &*cells {
        [Cell::Int(id)] => Some(*id),
        _ => None,
    };
    rows.rows.into_iter().map(id).collect()
}

impl Database for Tiers {
    fn query(&self, sql: &str) -> Result<Rows, Failure> {
        if let Some((table, ids)) = asks_for_ids(sql) {
            let there = self.hot()?.there(table, &ids);
            if let Some(found) = there {
                return self.answered(table, found, sql);
            }
        } else if let Some(search) = search::read(sql) {
            let found = self.hot()?.found(&search);
            if let Some(found) = found {
                self.hot()?.counts.searched += 1;
                return self.answered(&search.table, found, sql);
            }
        }
        if sql.starts_with("RELEASE ") {
            let own = self.cold.query(OWN)?.rows.into_iter().flatten();
            let own = own.filter_map(|cell| match cell {
                Cell::Text(id) => Some(id),
                _ => None,
            });
            self.hot()?.own.extend(own);
        }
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
        read: &mut dyn FnMut(usize, Near<'_>),
    ) -> Result<Option<Vec<i64>>, Failure> {
        let hot = self.hot()?;
        let compare = hot.compare;
        let mut cells: Vec<Vec<Option<Json>>> = vec![Vec::new(); columns.len()];
        let found = hot.read(table, ids, columns, &mut |column, cell| {
            if compare {
                cells[column].push(cell.json());
            }
            read(column, cell);
        });
        drop(hot);
        let Some(found) = found else {
            return Ok(None);
        };
        self.hot()?.counts.near += 1;
        if !compare {
            return Ok(Some(found));
        }
        let near = |(row, id): (usize, &i64)| {
            let cells = cells
                .iter()
                .map(|column| column.get(row).cloned().flatten());
            Some((*id, cells.collect::<Option<Vec<Json>>>()?))
        };
        let near: Option<Vec<(i64, Vec<Json>)>> = found.iter().enumerate().map(near).collect();
        let near = near.ok_or_else(|| Failure {
            state: String::new(),
            message: format!("the lanes have no JSON in a cell of {table}"),
        })?;
        let names: Vec<String> = columns.iter().map(|name| ident(name)).collect();
        let sql = format!(
            "SELECT row_to_json(q) FROM (SELECT id AS \"?id\"{} FROM {} WHERE id = ANY('{{{}}}'::int[]) ORDER BY id) q",
            names.iter().map(|name| format!(", {name}")).collect::<String>(),
            ident(table),
            numbers(ids)
        );
        let far = |rows: Rows| {
            let row = |cells: Vec<Cell>| match &*cells {
                [Cell::Json(row)] => {
                    let cells = columns.iter().map(|name| row.get(name).cloned());
                    Some((row["?id"].as_i64()?, cells.collect::<Option<Vec<_>>>()?))
                }
                _ => None,
            };
            rows.rows.into_iter().map(row).collect()
        };
        self.compared(table, &near, &sql, far)?;
        Ok(Some(found))
    }

    fn near_ids(&self, table: &str, column: &str, owner: i64) -> Result<Option<Vec<i64>>, Failure> {
        let Some(found) = self.hot()?.ids(table, column, owner) else {
            return Ok(None);
        };
        self.hot()?.counts.near += 1;
        let (from, by) = (ident(table), ident(column));
        let sql = format!("SELECT id FROM {from} WHERE {by} = {owner} ORDER BY id");
        self.compared(&format!("{table}.{column}"), &found, &sql, ids_of)?;
        Ok(Some(found))
    }

    fn near_links(&self, of: &Links<'_>, ids: &[i64]) -> Result<Option<Vec<Vec<i64>>>, Failure> {
        let Some(found) = self.hot()?.linked(of, ids) else {
            return Ok(None);
        };
        self.hot()?.counts.near += 1;
        let sql = format!(
            "SELECT {} FROM unnest('{{{}}}'::int[]) WITH ORDINALITY AS t(id, at) ORDER BY t.at",
            of.sql("t.id"),
            numbers(ids)
        );
        let read = |rows: Rows| {
            let list = |cells: Vec<Cell>| match &*cells {
                [Cell::Json(Json::Array(ids))] => ids.iter().map(Json::as_i64).collect(),
                _ => None,
            };
            rows.rows.into_iter().map(list).collect()
        };
        self.compared(of.relation, &found, &sql, read)?;
        Ok(Some(found))
    }

    fn forgets(&self) {
        self.cold.forgets();
    }

    fn file(&self, name: &str) -> Result<Option<String>, Failure> {
        self.cold.file(name)
    }

    fn has_files(&self) -> bool {
        self.cold.has_files()
    }

    fn keep(&self, name: &str, contents: Option<&[u8]>) -> Result<(), Failure> {
        self.cold.keep(name, contents)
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

    #[test]
    fn a_search_for_nothing_but_ids() {
        let said = asks_for_ids(
            "SELECT \"t\".\"id\" FROM \"t\" WHERE \"t\".\"id\" IN (3, 1) ORDER BY \"t\".\"id\"  ",
        );
        assert_eq!(said, Some(("t", vec![3, 1])));
        for other in [
            "SELECT \"t\".\"id\" FROM \"t\" WHERE \"t\".\"id\" IN (3) ORDER BY \"t\".\"id\" LIMIT 1",
            "SELECT \"t\".\"id\" FROM \"t\" WHERE \"t\".\"id\" IN (3) ORDER BY \"t\".\"id\" DESC",
            "SELECT \"t\".\"id\" FROM \"t\" WHERE \"t\".\"id\" IN (3)",
            "SELECT \"t\".\"id\" FROM \"t\" WHERE \"t\".\"id\" IN (SELECT 1) ORDER BY \"t\".\"id\"",
            "SELECT \"t\".\"id\" FROM \"t\" WHERE \"t\".\"a\" IN (3) ORDER BY \"t\".\"id\"",
            "SELECT \"t\".\"id\" FROM \"t\" WHERE (\"t\".\"id\" IN (3) AND \"t\".\"a\" = 1) ORDER BY \"t\".\"id\"",
        ] {
            assert_eq!(asks_for_ids(other), None, "{other}");
        }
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
