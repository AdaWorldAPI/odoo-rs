//! What Odoo's processes keep of the database between requests: which modules,
//! models, fields, access rights and rules there are.
//!
//! Odoo keeps these answers in its registry and its caches and asks one thing at
//! the start of each request (`Registry.check_signaling`): whether a process that
//! changed any of it said so in the `orm_signaling_*` tables. So does this, for
//! statements that read nothing but the tables of `data/kept_tables.tsv`. The signal
//! is read in the transaction that asks, so both are of the same snapshot.
//!
//! An action that changes what Odoo caches, as the groups of a user, clears its caches as
//! Odoo does (`registry.clear_cache`). It asks PostgreSQL from then on, and tells Odoo's
//! processes with its changes. No action writes to the tables themselves: that is refused.

use std::cell::{Cell, OnceCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, PoisonError};

use od_orm::database::{Cell as Column, Database, Failure, Links, Near, Rows};

use crate::near::{writes, Writes};

const TABLES: &str = include_str!("../../../data/kept_tables.tsv");

pub(crate) fn is_kept(table: &str) -> bool {
    let mut names = TABLES.lines().filter(|line| !line.starts_with('#'));
    names.any(|line| line.split('\t').next() == Some(table))
}

/// Odoo's signals: that of the registry and one for each group of caches
/// (`_CACHES_BY_KEY`).
const SIGNALS: [&str; 7] = [
    "registry",
    "default",
    "assets",
    "stable",
    "templates",
    "routing",
    "groups",
];

/// So many answers are kept at most.
const MOST: usize = 4096;

#[derive(Default)]
struct Held {
    /// Whether the database has the signals. It keeps them once it does.
    signals: bool,
    /// The signals that the answers belong to.
    said: String,
    answers: HashMap<String, Rows>,
}

impl Held {
    /// The signals are these now. What belongs to others is no answer any more.
    fn at(&mut self, said: &str) {
        if self.said != said {
            self.answers.clear();
            said.clone_into(&mut self.said);
        }
    }
}

/// The answers, for the sessions of a process on one database.
#[derive(Default)]
pub struct Kept {
    held: Mutex<Held>,
    /// Whether each answer is compared with PostgreSQL's.
    compare: bool,
}

/// Not what is in it.
impl std::fmt::Debug for Kept {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut shown = f.debug_struct("Kept");
        shown
            .field("answers", &self.held().answers.len())
            .finish_non_exhaustive()
    }
}

impl Kept {
    /// `compare` asks PostgreSQL for each answer too, and fails where it says
    /// something else.
    #[must_use]
    pub fn new(compare: bool) -> Self {
        Self {
            compare,
            ..Self::default()
        }
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        // Nothing that is half done can be seen in it.
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The signals as this transaction sees them; none where Odoo did not make
    /// them yet.
    fn said(&self, cold: &dyn Database) -> Result<Option<String>, Failure> {
        if !self.held().signals {
            let names = SIGNALS.map(|name| format!("'orm_signaling_{name}'"));
            let there = cold.query(&format!(
                "SELECT c.relname::text FROM pg_class c WHERE c.relnamespace = current_schema::regnamespace AND c.relname IN ({})",
                names.join(", ")
            ))?;
            if there.rows.len() < SIGNALS.len() {
                return Ok(None);
            }
            self.held().signals = true;
        }
        let last = SIGNALS
            .map(|name| format!("COALESCE((SELECT max(id) FROM orm_signaling_{name})::text, '')"));
        let said = cold.query(&format!("SELECT concat_ws(' ', {})", last.join(", ")))?;
        let said = said.rows.into_iter().flatten().next();
        Ok(match said {
            Some(Column::Text(said)) => Some(said),
            _ => None,
        })
    }
}

/// The kept answers in front of a database, for the length of a session.
pub struct Keeps {
    kept: &'static Kept,
    cold: Rc<dyn Database>,
    /// What the signals are in this transaction.
    said: OnceCell<Option<String>>,
    /// Whether a statement changed something.
    changed: Cell<bool>,
    /// The session changes what such answers follow from: it asks PostgreSQL itself from
    /// then on, and what it learns is for nobody else until the changes are kept.
    forgets: Cell<bool>,
}

impl Keeps {
    #[must_use]
    pub fn new(kept: &'static Kept, cold: Rc<dyn Database>) -> Self {
        Self {
            kept,
            cold,
            said: OnceCell::new(),
            changed: Cell::new(false),
            forgets: Cell::new(false),
        }
    }

    fn said(&self) -> Result<Option<&str>, Failure> {
        if self.said.get().is_none() {
            // Nobody else sets it.
            let _ = self.said.set(self.kept.said(&*self.cold)?);
        }
        Ok(self.said.get().and_then(Option::as_deref))
    }

    /// What Odoo's signals are in this session, for whoever keeps something that follows
    /// from these tables. `None` where nothing is to be kept.
    pub fn signals(&self) -> Result<Option<String>, Failure> {
        if self.kept.compare {
            return Ok(None);
        }
        Ok(self.said()?.map(str::to_owned))
    }

    /// Whether the session changed something so far.
    #[must_use]
    pub fn changed(&self) -> bool {
        self.changed.get()
    }

    /// Fails where PostgreSQL says something else than what is kept.
    fn compared(&self, sql: &str, near: &Rows) -> Result<(), Failure> {
        // Not every question says in which order.
        let sorted = |rows: &Rows| {
            let rows = rows.rows.iter().map(|row| format!("{row:?}"));
            let mut rows: Vec<String> = rows.collect();
            rows.sort_unstable();
            rows
        };
        let far = self.cold.query(sql)?;
        if far.names == near.names && sorted(&far) == sorted(near) {
            return Ok(());
        }
        Err(Failure {
            state: String::new(),
            message: format!("what is kept is not what PostgreSQL says of {sql}"),
        })
    }
}

impl Database for Keeps {
    fn query(&self, sql: &str) -> Result<Rows, Failure> {
        if self.forgets.get() && changes(sql).is_none() {
            return self.cold.query(sql);
        }
        let known = |said: &str| {
            let held = self.kept.held();
            let same = held.said == said;
            same.then(|| held.answers.get(sql).cloned()).flatten()
        };
        // What was kept of this statement says that it is one to keep.
        if let Some(known) = self.said.get().and_then(Option::as_deref).and_then(known) {
            if self.kept.compare {
                self.compared(sql, &known)?;
            }
            return Ok(known);
        }
        if let Some(table) = changes(sql) {
            return Err(Failure {
                state: String::new(),
                message: format!(
                    "{table} changes, of which Odoo's processes would have to be told"
                ),
            });
        }
        if !reads_what_is_kept(sql) {
            if writes(sql) != Writes::Nothing {
                self.changed.set(true);
            }
            return self.cold.query(sql);
        }
        let Some(said) = self.said()? else {
            return self.cold.query(sql);
        };
        if let Some(known) = known(said) {
            if self.kept.compare {
                self.compared(sql, &known)?;
            }
            return Ok(known);
        }
        let answer = self.cold.query(sql)?;
        // Odoo tells nobody of a new external id, so that there is none is no
        // answer for later.
        if answer.rows.is_empty() && sql.contains("ir_model_data") {
            return Ok(answer);
        }
        let mut held = self.kept.held();
        held.at(said);
        if held.answers.len() < MOST {
            held.answers.insert(sql.to_owned(), answer.clone());
        }
        Ok(answer)
    }

    fn write(&self, table: &str, ids: &[i64], sql: &str) -> Result<Rows, Failure> {
        if is_kept(table) {
            return self.query(sql);
        }
        self.changed.set(true);
        self.cold.write(table, ids, sql)
    }

    fn near_rows(
        &self,
        table: &str,
        ids: &[i64],
        columns: &[&str],
        read: &mut dyn FnMut(usize, Near<'_>),
    ) -> Result<Option<Vec<i64>>, Failure> {
        self.cold.near_rows(table, ids, columns, read)
    }

    fn near_ids(&self, table: &str, column: &str, owner: i64) -> Result<Option<Vec<i64>>, Failure> {
        self.cold.near_ids(table, column, owner)
    }

    fn near_links(&self, of: &Links<'_>, ids: &[i64]) -> Result<Option<Vec<Vec<i64>>>, Failure> {
        self.cold.near_links(of, ids)
    }

    fn forgets(&self) {
        self.changed.set(true);
        self.forgets.set(true);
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

/// The table of which something is kept that a statement changes.
fn changes(sql: &str) -> Option<String> {
    match writes(sql) {
        Writes::Nothing => None,
        Writes::Table { name, .. } => is_kept(&name).then_some(name),
        // Which one it writes is not known, so each that it names may be.
        Writes::Any => {
            let words = tokens(sql);
            let change = [
                "INSERT", "UPDATE", "DELETE", "MERGE", "TRUNCATE", "COPY", "CALL", "DO",
            ];
            let is_change = |word: &&str| change.iter().any(|c| word.eq_ignore_ascii_case(c));
            // Such a word in a text changes nothing.
            words.iter().find(|word| is_change(word))?;
            let mut words = words.into_iter();
            words.find(|word| is_kept(word)).map(str::to_owned)
        }
    }
}

/// The words of a statement, without the marks of an identifier, and each other
/// character on its own. A text in it is `'`.
fn tokens(sql: &str) -> Vec<&str> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let (mut found, mut rest) = (Vec::new(), sql);
    while let Some(first) = rest.chars().next() {
        let length = match first {
            // A doubled one ends a text and begins another.
            '\'' => rest[1..].find('\'').map_or(rest.len(), |end| end + 2),
            '"' => rest[1..].find('"').map_or(rest.len(), |end| end + 2),
            c if is_word(c) => rest.find(|c| !is_word(c)).unwrap_or(rest.len()),
            c => c.len_utf8(),
        };
        let (token, after) = rest.split_at(length);
        rest = after;
        match first {
            '\'' => found.push("'"),
            '"' => found.push(token.trim_matches('"')),
            c if c.is_whitespace() => {}
            _ => found.push(token),
        }
    }
    found
}

/// Whether a statement reads tables of which Odoo keeps what it read, and nothing
/// else that could say something else tomorrow. When in doubt it does not.
fn reads_what_is_kept(sql: &str) -> bool {
    let words = tokens(sql);
    let is = |at: usize, of: &[&str]| {
        let word = words.get(at);
        word.is_some_and(|word| of.iter().any(|known| word.eq_ignore_ascii_case(known)))
    };
    // A text with a backslash may end elsewhere.
    if !is(0, &["SELECT"]) || sql.contains('\\') {
        return false;
    }
    // Another table may follow what is at `at`, after its name here.
    let goes_on = |at: usize| {
        let name = if is(at, &["AS"]) { at + 1 } else { at };
        is(at, &[","]) || !is(name, &[")"]) && is(name + 1, &[","])
    };
    let mut tables = 0;
    // For each parenthesis whether a table stands for what is in it.
    let mut open: Vec<bool> = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let after_from = at > 0 && is(at - 1, &["FROM", "JOIN"]);
        if is(at, &["("]) {
            open.push(after_from);
        } else if is(at, &[")"]) {
            if open.pop().unwrap_or(true) && goes_on(at + 1) {
                return false;
            }
        } else if after_from {
            if !is_kept(word) || is(at + 1, &[".", "("]) || goes_on(at + 1) {
                return false;
            }
            tables += 1;
        }
        // Whether a word is the name of a column is not looked at.
        let moves = [
            "nextval",
            "setval",
            "currval",
            "random",
            "now",
            "clock_timestamp",
            "current_timestamp",
            "current_date",
            "current_time",
            "localtimestamp",
            "current_setting",
            "set_config",
            "pg_try_advisory_xact_lock",
            "pg_advisory_xact_lock",
            "INTO",
            "FOR",
            "LATERAL",
            "TABLE",
            "UNION",
            "WITH",
            "TABLESAMPLE",
        ];
        if is(at, &moves) {
            return false;
        }
    }
    if tables == 0 {
        return false;
    }
    // Odoo tells of new external ids of groups only: for others a search is none.
    let names = words.contains(&"ir_model_data");
    let by_name = words.windows(3).any(|w| w == ["name", "=", "'"])
        && words.windows(3).any(|w| w == ["module", "=", "'"]);
    let by_id = words.windows(5).any(|w| w == ["t", ".", "id", "=", "ANY"]);
    !names || by_name || by_id || sql.contains("\"ir_model_data\".\"model\" IN ('res.groups')")
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use od_orm::database::Cell;

    use super::*;

    #[test]
    fn what_is_kept() {
        for sql in [
            "SELECT name::text FROM ir_module_module WHERE state IN ('installed', 'to upgrade') ORDER BY name",
            "\n SELECT r.id FROM ir_rule r JOIN ir_model m ON (r.model_id=m.id) WHERE m.model = 'account.move' AND r.id IN (SELECT rule_group_id FROM rule_group_rel rg WHERE rg.group_id IN (1, 2)) ORDER BY r.id",
            "SELECT row_to_json(q) FROM (SELECT t.id, (SELECT json_agg(x.id ORDER BY x.name, x.id) FROM res_groups x), t.\"name\" AS \"name\" FROM ir_rule t WHERE t.id = ANY('{93}'::int[]) ORDER BY t.id) q",
            "SELECT model, res_id FROM ir_model_data WHERE module='base' AND name='group_user'",
            "SELECT \"ir_model_data\".\"id\" FROM \"ir_model_data\" WHERE (\"ir_model_data\".\"model\" IN ('res.groups') AND \"ir_model_data\".\"res_id\" IN (1))",
            "SELECT id FROM res_lang WHERE name = 'FROM account_move, now()'",
            "SELECT DISTINCT ON (f.model, f.name) f.model::text, d.json_value::json FROM ir_default d JOIN ir_model_fields f ON f.id = d.field_id WHERE COALESCE(d.user_id, 1) = 1 ORDER BY f.model, f.name, d.user_id NULLS LAST, d.id",
        ] {
            assert!(reads_what_is_kept(sql), "{sql}");
        }
        for sql in [
            "SELECT 1",
            "SELECT id FROM account_move",
            "SELECT id FROM ir_rule, account_move",
            "SELECT id FROM ir_rule r, account_move",
            "SELECT id FROM ir_rule AS r, account_move",
            "SELECT id FROM (SELECT id FROM ir_rule) r, account_move",
            "SELECT id FROM ir_rule WHERE id IN (SELECT rule FROM account_move)",
            "SELECT id FROM ir_rule JOIN \"res_groups_users_rel\" ON true",
            "SELECT id FROM other.ir_rule",
            "SELECT id FROM ir_rule WHERE create_date < now()",
            "SELECT id FROM ir_rule FOR UPDATE",
            "SELECT id FROM ir_rule WHERE name = E'\\' FROM account_move'",
            "SELECT nextval('x') FROM ir_rule",
            "SELECT \"ir_model_data\".\"id\" FROM \"ir_model_data\" WHERE \"ir_model_data\".\"model\" IN ('res.partner')",
            "UPDATE ir_rule SET active = true",
        ] {
            assert!(!reads_what_is_kept(sql), "{sql}");
        }
    }

    #[test]
    fn what_changes_it() {
        for (sql, table) in [
            ("UPDATE \"ir_rule\" SET active = true", Some("ir_rule")),
            ("DELETE FROM res_groups WHERE id = 1", Some("res_groups")),
            (
                "WITH a AS (DELETE FROM ir_rule RETURNING id) SELECT id FROM a",
                Some("ir_rule"),
            ),
            ("UPDATE account_move SET x = 1", None),
            ("SELECT id FROM ir_rule WHERE name = 'do delete'", None),
            ("SELECT id FROM ir_rule FOR UPDATE", None),
        ] {
            assert_eq!(changes(sql).as_deref(), table, "{sql}");
        }
    }

    #[derive(Default)]
    struct Fake {
        answers: RefCell<BTreeMap<String, Vec<Cell>>>,
        asked: RefCell<Vec<String>>,
        signals: RefCell<Option<&'static str>>,
    }

    impl Database for Fake {
        fn query(&self, sql: &str) -> Result<Rows, Failure> {
            let of = |cells: Vec<Cell>| Rows {
                names: vec!["x".to_owned()],
                rows: cells.into_iter().map(|cell| vec![cell]).collect(),
            };
            let text = |s: &str| Cell::Text(s.to_owned());
            let signals = *self.signals.borrow();
            if sql.contains("max(id) FROM orm_signaling_") {
                return Ok(of(vec![text(signals.unwrap())]));
            }
            if sql.contains("'orm_signaling_") {
                return Ok(of(
                    signals.map_or(Vec::new(), |_| SIGNALS.map(text).to_vec())
                ));
            }
            self.asked.borrow_mut().push(sql.to_owned());
            Ok(of(self
                .answers
                .borrow()
                .get(sql)
                .cloned()
                .unwrap_or_default()))
        }
    }

    const RULES: &str = "SELECT id FROM ir_rule";

    fn ask(kept: &'static Kept, fake: &Rc<Fake>, sql: &str) -> Result<Vec<Vec<Cell>>, Failure> {
        let cold: Rc<dyn Database> = Rc::<Fake>::clone(fake);
        Ok(Keeps::new(kept, cold).query(sql)?.rows)
    }

    fn says(fake: &Fake, sql: &str, id: i64) {
        let mut answers = fake.answers.borrow_mut();
        answers.insert(sql.to_owned(), vec![Cell::Int(id)]);
    }

    #[test]
    fn an_answer_is_kept_until_odoo_says_otherwise() {
        let kept: &'static Kept = Box::leak(Box::default());
        let fake = Rc::new(Fake::default());
        says(&fake, RULES, 1);
        // Without the signals nobody can say otherwise.
        for _ in 0..2 {
            ask(kept, &fake, RULES).unwrap();
        }
        assert_eq!(fake.asked.take().len(), 2);
        *fake.signals.borrow_mut() = Some("1 1 1 1 1 1 1");
        for _ in 0..3 {
            assert_eq!(ask(kept, &fake, RULES).unwrap(), [[Cell::Int(1)]]);
        }
        assert_eq!(fake.asked.take(), [RULES]);
        *fake.signals.borrow_mut() = Some("1 2 1 1 1 1 1");
        says(&fake, RULES, 2);
        assert_eq!(ask(kept, &fake, RULES).unwrap(), [[Cell::Int(2)]]);
        // One that still sees what was before does not get what is now.
        *fake.signals.borrow_mut() = Some("1 1 1 1 1 1 1");
        says(&fake, RULES, 1);
        assert_eq!(ask(kept, &fake, RULES).unwrap(), [[Cell::Int(1)]]);
        assert!(ask(kept, &fake, "DELETE FROM ir_rule").is_err());
    }

    /// What a session sees of its own changes is no answer for others, and what others
    /// were told is none for it.
    #[test]
    fn who_changes_it_asks_and_keeps_nothing() {
        let kept: &'static Kept = Box::leak(Box::default());
        let fake = Rc::new(Fake::default());
        *fake.signals.borrow_mut() = Some("1 1 1 1 1 1 1");
        says(&fake, RULES, 1);
        let session = Keeps::new(kept, Rc::<Fake>::clone(&fake));
        let ids = |rows: Rows| rows.rows;
        assert_eq!(ids(session.query(RULES).unwrap()), [[Cell::Int(1)]]);
        assert!(!session.changed());
        session.forgets();
        assert!(session.changed());
        says(&fake, RULES, 2);
        assert_eq!(ids(session.query(RULES).unwrap()), [[Cell::Int(2)]]);
        assert!(session.query("DELETE FROM ir_rule").is_err());
        assert_eq!(ask(kept, &fake, RULES).unwrap(), [[Cell::Int(1)]]);
    }

    #[test]
    fn no_external_id_is_no_answer_for_later() {
        let kept: &'static Kept = Box::leak(Box::default());
        let fake = Rc::new(Fake::default());
        *fake.signals.borrow_mut() = Some("1 1 1 1 1 1 1");
        let sql = "SELECT res_id FROM ir_model_data WHERE module='a' AND name='b'";
        assert!(ask(kept, &fake, sql).unwrap().is_empty());
        says(&fake, sql, 7);
        assert_eq!(ask(kept, &fake, sql).unwrap(), [[Cell::Int(7)]]);
    }

    #[test]
    fn a_comparison_finds_what_is_not_so() {
        let kept: &'static Kept = Box::leak(Box::new(Kept::new(true)));
        let fake = Rc::new(Fake::default());
        *fake.signals.borrow_mut() = Some("1 1 1 1 1 1 1");
        says(&fake, RULES, 1);
        for _ in 0..2 {
            ask(kept, &fake, RULES).unwrap();
        }
        says(&fake, RULES, 2);
        assert!(ask(kept, &fake, RULES).is_err());
    }
}
