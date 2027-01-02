//! Records in memory with the semantics of Odoo's ORM: a computed field is
//! computed when it is read and recomputed after something it depends on
//! changed, a related field reads through, a one2many is the other side of its
//! many2one, and amounts are rounded when they are assigned.
//!
//! What is there is said by a presence bit, on each record and on each value,
//! as in `lance-graph-quack`: `value 0, present` is a zero, `value 0, not
//! present` is SQL's NULL, and there is no other NULL. A deletion clears the
//! bits and the values and leaves every position where it was, so no id is ever
//! given to another record.
//!
//! The store never fills a gap. Reading a field of a loaded record that was
//! not loaded, one whose compute method is not compiled, or a default that was
//! not given is an error that names it.

use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use ruff_python_polyfill::{
    builtins, context, func, iter, ops, Args, Ctx, Date, DateTime, Dict, Env, Exc, FieldType, Host,
    Records, Value, R,
};

use crate::columns::{Record, RecordMut, Table, Tables};
use crate::database::{decode_json, Cell as Column, Database};
use crate::registry::{ordered_by, Dependent, Field, Registry};
use crate::triggers::{Id, Triggers};

/// Values by the name of their field.
type Named = Vec<(Rc<str>, Value)>;
/// The commands for a list, by the records that have it.
type Lists = Vec<(Rc<[i64]>, Value)>;

/// What the commands for a one2many leave until all of them are read.
#[derive(Default)]
struct Waiting {
    create: Vec<Value>,
    delete: Vec<i64>,
    /// Lines by the record they are linked to.
    link: Vec<(i64, Vec<i64>)>,
}

impl Waiting {
    fn link(&mut self, to: i64, lines: &[i64]) {
        let at = self.link.iter().position(|(id, _)| *id == to);
        let at = at.unwrap_or_else(|| {
            self.link.push((to, Vec::new()));
            self.link.len() - 1
        });
        self.link[at].1.extend_from_slice(lines);
        once(&mut self.link[at].1);
    }
}

/// Each id where it first is.
fn once(ids: &mut Vec<i64>) {
    let mut seen = BTreeSet::new();
    ids.retain(|id| seen.insert(*id));
}

/// The ids in a list of them.
fn ids_in(ids: &Value) -> R<Vec<i64>> {
    let id = |id: Value| match id {
        Value::Int(id) => Ok(id),
        other => number_of(&other).ok_or_else(|| Exc::type_error(format!("the id {other:?}"))),
    };
    let mut ids: Vec<i64> = iter(ids)?
        .collect()?
        .into_iter()
        .map(id)
        .collect::<R<_>>()?;
    once(&mut ids);
    Ok(ids)
}

mod live;

use live::{Live, LOG};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Current,
    /// Computed, and something it depends on changed since.
    Stale,
    /// The same, and what the database has is not known here.
    Due,
    /// Nothing is known here any more, not even that it is NULL.
    Cleared,
}

#[derive(Debug, Clone)]
struct Slot {
    /// Zero when it is not present. Read it through [`Slot::shown`].
    value: Value,
    /// Clear for NULL.
    present: bool,
    state: State,
    /// Given by whoever loaded the record, not computed or written here.
    loaded: bool,
    /// When it came to be due, among everything that did: zero for what
    /// was never marked.
    marked: u64,
}

const ZERO: Value = Value::Int(0);

impl Default for Slot {
    fn default() -> Self {
        Self::null()
    }
}

impl Slot {
    /// A value as the column of the field takes it: NULL where Odoo stores that.
    fn of(field: Option<&Field>, value: Value) -> Self {
        if field.is_some_and(|f| f.is_null(&value)) {
            return Self::null();
        }
        Self {
            value,
            present: true,
            state: State::Current,
            loaded: false,
            marked: 0,
        }
    }

    fn null() -> Self {
        Self {
            value: ZERO,
            present: false,
            state: State::Current,
            loaded: false,
            marked: 0,
        }
    }

    fn clear(&mut self) {
        *self = Self {
            state: State::Cleared,
            ..Self::null()
        };
    }

    fn stale(&self) -> bool {
        matches!(self.state, State::Stale | State::Due)
    }

    /// The value as Python sees it: NULL is the empty value of its field.
    fn shown(self, field: &Field, env: &Rc<Env>) -> Value {
        if self.present {
            self.value
        } else {
            Store::empty(field, env)
        }
    }
}

#[derive(Debug, Default)]
struct Row {
    /// Clear for a deleted record.
    present: bool,
    /// Created here, so a field without a value is empty, not unknown.
    created: bool,
    /// The same, for as long as the transaction.
    made: bool,
    /// While a new record is given its values: the names of these. Every other
    /// stored field is empty, and none is computed yet.
    given: Option<Rc<[Rc<str>]>>,
    /// Of one that is not stored: the stored record that it stands for.
    origin: Option<i64>,
    /// Of the same: what a form calls it, where it has no such record.
    reference: Option<Value>,
    /// Made by `new()` or for a form: its one2many fields lead to what they
    /// were given, as in Odoo's cache, and not to all that lead here.
    form: bool,
    /// Of such a one: the records of its one2many fields that are known, and
    /// `None` for one that is to be computed again.
    lists: BTreeMap<String, Option<Vec<i64>>>,
}

impl Row {
    /// One that the database has.
    fn found() -> Self {
        Self {
            present: true,
            ..Self::default()
        }
    }

    fn new() -> Self {
        Self {
            present: true,
            created: true,
            made: true,
            ..Self::default()
        }
    }
}

impl<'a> Record<'a, Row, Slot> {
    /// The slot of a field of which something is known.
    fn slot(self, field: &str) -> Option<&'a Slot> {
        self.get(field)
            .filter(|slot| self.present && slot.state != State::Cleared)
    }
}

impl RecordMut<'_, Row, Slot> {
    /// Delete the record. Its position stays.
    fn clear(&mut self) {
        self.present = false;
        self.each(|_, slot| slot.clear());
    }
}

/// What is known of the records of all models.
type Rows = Tables<Row, Slot>;
/// A field of a record.
type Place = (String, i64, String);

/// Fields of models that changed, each with the records it changed on.
type Changed = Vec<((String, String), Vec<i64>)>;

/// What [`Store::told_together`] collects.
#[derive(Debug, Default)]
struct Joint {
    model: String,
    ids: Vec<i64>,
    /// The fields that changed, each with its model and the records it
    /// changed on, in the order in which they first changed. A list on the
    /// other side of a many2one of theirs is among them.
    changed: Changed,
    /// That, as it was when each of the savepoints began that are open.
    before: Vec<Changed>,
    /// Of a `write`: the fields it was given. What else changed since a savepoint is
    /// forgotten where that is rolled back, for only of these it tells at its end.
    given: Option<Vec<String>>,
}

/// What was held as it is when each of several changes was made: the fields
/// that were protected and the methods that were computing then, one set for
/// each change. With no change there is nothing held.
#[derive(Debug, Clone, Default)]
pub(crate) struct Held(Vec<Rc<HashSet<Place>>>);

/// Fields or methods of records that are held right now, which counts how
/// often it was changed: what a change holds is asked for much more often.
#[derive(Default)]
struct Holding {
    places: RefCell<HashSet<Place>>,
    changes: Cell<u64>,
}

impl Holding {
    fn borrow(&self) -> std::cell::Ref<'_, HashSet<Place>> {
        self.places.borrow()
    }

    fn borrow_mut(&self) -> std::cell::RefMut<'_, HashSet<Place>> {
        self.changes.set(self.changes.get() + 1);
        self.places.borrow_mut()
    }
}

impl Held {
    /// What one change held, on top of what `self` holds already at every
    /// step that led to the change.
    fn after(&self, now: &Rc<HashSet<Place>>) -> Self {
        if self.0.is_empty() {
            return Self(vec![Rc::clone(now)]);
        }
        let with = |earlier: &Rc<HashSet<Place>>| match () {
            () if now.is_subset(earlier) => Rc::clone(earlier),
            () if earlier.is_subset(now) => Rc::clone(now),
            () => Rc::new(earlier.union(now).cloned().collect()),
        };
        let mut all = Self::default();
        all.and(Self(self.0.iter().map(with).collect()));
        all
    }

    /// Another change waits for the same search: it marks what it does not
    /// hold itself.
    fn and(&mut self, other: Self) {
        // What a set holds, one with more in it holds too, so that one says
        // nothing more. Without this there is a set for every way in which
        // changes led to each other, of which there is no end in practice.
        for set in other.0 {
            if self
                .0
                .iter()
                .any(|known| Rc::ptr_eq(known, &set) || known.is_subset(&set))
            {
                continue;
            }
            self.0.retain(|known| !set.is_subset(known));
            self.0.push(set);
        }
    }

    /// Whether every change held a field, as the field or as the method that
    /// computes it.
    fn holds(&self, field: &Place, method: &Place) -> bool {
        let held = |set: &Rc<HashSet<Place>>| set.contains(field) || set.contains(method);
        !self.0.is_empty() && self.0.iter().all(held)
    }
}
/// Answers a method the slice leaves to its host.
pub type Answer = fn(&Store, &Ctx, &Records, Args) -> R;
/// A term of a module in a language, by these three; `None` when nobody
/// translated it.
pub type Texts = fn(module: &str, language: &str, term: &str) -> Option<&'static str>;
/// What Odoo's cleaning leaves of a text with markup that a field of a model
/// is given, where that is known. A text that it leaves as it is comes back
/// unchanged, also when a record is copied; any text that this knows nothing
/// of is refused, since cleaning it is lxml's work.
pub type Clean = fn(model: &str, field: &str, text: &str) -> Option<String>;
/// Answers a function that is not compiled.
pub type Function = fn(&Store, &Ctx, Args) -> R;

/// Where a field is in the order of what a change makes due.
type Places = HashMap<Id, usize>;
/// What a change of a field of a model makes due.
type Ways = HashMap<(String, String), Rc<Vec<Dependent>>>;

/// How often each of two things changed.
type Changes = (u64, u64);

#[derive(Default)]
struct Inner {
    registry: Arc<Registry>,
    rows: RefCell<Rows>,
    next_id: Cell<i64>,
    /// `(model, id, compute method)` running now.
    computing: Holding,
    /// The related fields that are computed now, each by its own name.
    relating: Holding,
    /// Fields whose value the running write gives, which no change recomputes.
    protected: Holding,
    /// Both of these as they were after so many changes of each.
    held_now: RefCell<Option<(Changes, Rc<HashSet<Place>>)>>,
    answers: BTreeMap<&'static str, Answer>,
    functions: BTreeMap<&'static str, Function>,
    texts: Option<Texts>,
    clean: Option<Clean>,
    complete: Option<BTreeSet<(String, String)>>,
    /// The database behind the records, if there is one.
    live: Option<Live>,
    notes: RefCell<BTreeMap<(&'static str, i64), Value>>,
    /// `env.cr.cache`, a dictionary that lives as long as the transaction.
    cache: OnceCell<Value>,
    /// `cr.precommit`: what is to be done before the changes are kept.
    precommit: OnceCell<Value>,
    /// The caches of Odoo that were cleared, `registry.cache_invalidated`.
    forgotten: RefCell<BTreeSet<String>>,
    /// The addons that the database has installed.
    installed: OnceCell<BTreeSet<String>>,
    /// `registry.field_computed`: a computed field, and those computed with it.
    field_computed: OnceCell<Value>,
    field_depends: OnceCell<Value>,
    /// By model and number, the `NewId` of a record that is not stored.
    new_ids: RefCell<BTreeMap<(String, i64), Value>>,
    /// By model and stored record, the one that is not stored and stands for it.
    stand_ins: RefCell<BTreeMap<(String, i64), i64>>,
    /// By model, what is called after a form changed a field.
    onchange_methods: RefCell<BTreeMap<String, Value>>,
    field_triggers: OnceCell<Value>,
    /// `registry._field_trigger_trees`: what Odoo's registry has worked out
    /// of `_field_triggers` so far.
    trigger_trees: OnceCell<Value>,
    field_inverses: OnceCell<Value>,
    not_null_fields: OnceCell<Value>,
    /// What the database says of the fields of a model, by what it was asked with.
    of_fields: RefCell<HashMap<(&'static str, String), Rc<OfFields>>>,
    /// By model, the names of its fields.
    field_names: RefCell<BTreeMap<String, Rc<[Rc<str>]>>>,
    triggers: Option<&'static Triggers>,
    /// What is due by field, and which of them was the first to be so.
    /// By field: its turn, and the records in the order they came to be due.
    due: RefCell<BTreeMap<Id, (usize, Vec<i64>)>>,
    turns: Cell<usize>,
    /// How many times something came to be due.
    stamps: Cell<u64>,
    /// While a search runs that Odoo makes when a change is made: how much
    /// was due at that change. What came to be due after it is read as it
    /// is, for Odoo had not marked it yet.
    frontier: Cell<Option<u64>>,
    /// The model that a write is made on now, and the stamp it began at.
    writing: RefCell<Option<(String, u64)>>,
    /// The stamp that a search counts from which is made for the change that is
    /// marked now, where that is not the present one.
    since: Cell<Option<u64>>,
    /// Whether what depends on a field may be led to by another way once it
    /// changed, for the fields that were asked for.
    modifying: RefCell<HashMap<Id, bool>>,
    /// Marked by the change that goes on now.
    marked: RefCell<Vec<Place>>,
    /// The order of what is due after changes that there were, by the model and
    /// the fields.
    places: RefCell<HashMap<Vec<String>, Rc<Places>>>,
    /// What a change of a field makes due, by the model and the field.
    ways: RefCell<Ways>,
    /// The records of one `create` or `write`, and which of their fields
    /// changed: what depends on these is told once, for all the records.
    joint: RefCell<Option<Joint>>,
    /// The records that are not stored and stand for those of one `create`,
    /// while what they are stored with is computed: a method computes it on
    /// all of them at once.
    together: RefCell<Option<(String, Vec<i64>)>>,
    /// The lines of a list, one of which is written now.
    written_with: RefCell<Option<(String, Vec<i64>)>>,
    /// What [`Store::prepare`] was given with the defaults, for [`Store::prepared`].
    given: RefCell<Vec<Value>>,
    /// Whether the model that a relation leads to has a one2many that reads
    /// it back, by the model and the field of the relation.
    read_back: RefCell<HashMap<(String, String), bool>>,
    /// The same of what is still searched for, after all changes before that.
    deferred: RefCell<Places>,
    /// Of the session, which learns of its user once the store is there.
    env: RefCell<Rc<Env>>,
    today: Option<Date>,
    company: i64,
    user: i64,
}

/// The records and the registry they follow. A clone is another handle.
#[derive(Clone)]
pub struct Store(Rc<Inner>);

/// What a [`Store`] needs besides the registry.
#[derive(Default)]
pub struct Setup {
    /// Many stores can share it.
    pub registry: Arc<Registry>,
    /// Without them, what is due is computed as the fields are declared.
    pub triggers: Option<&'static Triggers>,
    /// The company of an environment that names none.
    pub company: i64,
    /// Whose environment it is; 0 for Odoo's own user.
    pub user: i64,
    pub today: Option<Date>,
    /// The context of whatever nobody gave one.
    pub context: Dict,
    /// By method name, or by `model.method`, which wins.
    pub answers: BTreeMap<&'static str, Answer>,
    /// By qualified name.
    pub functions: BTreeMap<&'static str, Function>,
    /// Without it, a text in another language than English is an error.
    pub texts: Option<Texts>,
    /// Without it, every text with markup is refused.
    pub clean: Option<Clean>,
    /// The one2many fields, by model and name, whose records are all loaded
    /// with it. Reading another list is an error. `None`: all are complete.
    pub complete: Option<BTreeSet<(String, String)>>,
    /// The transaction the records are read from and written to. Without one
    /// there is only what is loaded.
    pub database: Option<Rc<dyn Database>>,
}

fn text(value: &Value) -> R<Rc<str>> {
    match value {
        Value::Str(s) => Ok(Rc::clone(s)),
        other => Err(Exc::type_error(format!(
            "a name that is a '{}'",
            other.type_name()
        ))),
    }
}

/// A default, which JSON can hold.
fn constant(value: &serde_json::Value) -> R {
    Ok(match value {
        serde_json::Value::Bool(b) => Value::Bool(*b),
        serde_json::Value::String(s) => Value::str(s.as_str()),
        serde_json::Value::Number(n) => match (n.as_i64(), n.as_f64()) {
            (Some(i), _) => Value::Int(i),
            (None, Some(f)) => Value::Float(f),
            _ => return Err(Exc::not_lowered("this default")),
        },
        _ => return Err(Exc::not_lowered("this default")),
    })
}

/// A plain value of a field, in which Odoo has tuples or lists alike.
fn plain(value: &serde_json::Value) -> R {
    match value {
        serde_json::Value::Null => Ok(Value::None),
        serde_json::Value::Array(all) => all.iter().map(plain).collect::<R<_>>().map(Value::tuple),
        serde_json::Value::Object(all) => {
            let mut dict = Dict::default();
            for (key, value) in all {
                dict.insert(Value::str(key.as_str()), plain(value)?)?;
            }
            Ok(Value::dict(dict))
        }
        value => constant(value),
    }
}

/// What a field has that the table of the registry leaves out.
const NOT_KNOWN: &[&str] = &[
    "_args__",
    "_base_fields__",
    "_depends",
    "_depends_context",
    "_direct",
    "_explicit",
    "_extra_keys__",
    "_module",
    "_modules",
    "_sequence",
    "_setup_done",
    "_toplevel",
    "default",
    "help",
    "string",
];

fn single(model: &str, id: i64, env: &Rc<Env>) -> Value {
    Value::records(model, vec![id], Rc::clone(env))
}

impl Store {
    /// What a field can be where a function says it, and not its table.
    fn selection_of(&self, ctx: &Ctx, model: &str, field: &Field, env: &Value) -> R {
        let name = &field.name;
        let known = format!("selection {model}.{name}");
        let (Some(answer), Value::Env(of)) = (self.0.answers.get(known.as_str()), env) else {
            return match self.field_behind(model, name, false)? {
                Value::None => Err(Exc::not_lowered(known)),
                behind => {
                    let env = Args::new().pos(env.clone());
                    ops::call_method(ctx, &behind, "_description_selection", env)
                }
            };
        };
        let none = Value::records(model, Vec::new(), Rc::clone(of));
        let Value::Records(none) = &none else {
            return Err(Exc::not_lowered(known));
        };
        answer(self, ctx, none, Args::new())
    }

    /// The field that another one is related to, or only one that it inherits, or nothing.
    fn field_behind(&self, model: &str, name: &str, inherited: bool) -> R {
        let field = self.known(model, name)?;
        let Some((last, path)) = field.related.split_last() else {
            return Ok(Value::None);
        };
        if inherited && !field.is_inherited() {
            return Ok(Value::None);
        }
        let mut of = model;
        for step in path {
            of = &self.known(of, step)?.comodel;
        }
        self.known(of, last)?;
        Ok(Value::Field(Rc::new((of.into(), last.as_str().into()))))
    }

    pub fn new(setup: Setup) -> Self {
        let models = setup.registry.models();
        let models = models.map(|model| (model.to_owned(), setup.registry.table(model)));
        let models = models.collect();
        Self(Rc::new(Inner {
            registry: setup.registry,
            triggers: setup.triggers,
            next_id: Cell::new(1),
            answers: setup.answers,
            functions: setup.functions,
            texts: setup.texts,
            clean: setup.clean,
            complete: setup.complete,
            live: setup.database.map(|database| Live::new(database, models)),
            today: setup.today,
            company: setup.company,
            user: if setup.user == 0 { 1 } else { setup.user },
            env: RefCell::new(Rc::new(Env {
                // The first user is the superuser, as for Odoo.
                su: setup.user <= 1,
                context: Rc::new(setup.context),
                ..Env::default()
            })),
            ..Inner::default()
        }))
    }

    /// Open another session of the same user in the same company, with this database:
    /// no record is known any more, and what the registry says is. It is `false` after a
    /// session that left something to do behind, and then this is not used again.
    #[must_use]
    pub fn open_again(&self, database: Rc<dyn Database>) -> bool {
        // Every field, so that none is forgotten that is of one session.
        let Inner {
            registry: _,
            answers: _,
            functions: _,
            texts: _,
            clean: _,
            complete: _,
            installed: _,
            field_computed: _,
            field_depends: _,
            onchange_methods: _,
            field_triggers: _,
            trigger_trees: _,
            field_inverses: _,
            not_null_fields: _,
            of_fields: _,
            field_names: _,
            triggers: _,
            places: _,
            ways: _,
            modifying: _,
            read_back: _,
            env: _,
            today: _,
            company: _,
            user: _,
            rows,
            next_id,
            computing,
            relating,
            protected,
            held_now,
            live,
            notes,
            cache,
            precommit,
            forgotten,
            new_ids,
            stand_ins,
            due,
            turns,
            stamps,
            frontier,
            writing,
            since,
            marked,
            joint,
            together,
            written_with,
            given,
            deferred,
        } = &*self.0;
        let Some(live) = live else {
            return false;
        };
        let held = |of: &Holding| !of.places.borrow().is_empty();
        if precommit.get().is_some() || held(computing) || held(relating) || held(protected) {
            return false;
        }
        rows.take();
        next_id.set(1);
        held_now.take();
        live.begin(database);
        notes.take();
        if let Some(Value::Dict(cache)) = cache.get() {
            cache.borrow_mut().map.clear();
        }
        new_ids.take();
        stand_ins.take();
        due.take();
        turns.set(0);
        stamps.set(0);
        frontier.set(None);
        writing.take();
        since.set(None);
        marked.take();
        joint.take();
        together.take();
        written_with.take();
        given.take();
        deferred.take();
        forgotten.take();
        true
    }

    pub fn user(&self) -> i64 {
        self.0.user
    }

    pub fn registry(&self) -> &Registry {
        &self.0.registry
    }

    /// Put a stored value of a record that exists. Ids of new records start
    /// after the highest.
    pub fn load(&self, model: &str, id: i64, field: &str, value: Value) {
        let known = self.0.registry.field(model, field);
        self.load_slot(model, id, field, Slot::of(known, value));
    }

    /// Put the NULL of a record that exists, which also a number can be.
    pub fn load_null(&self, model: &str, id: i64, field: &str) {
        self.load_slot(model, id, field, Slot::null());
    }

    fn load_slot(&self, model: &str, id: i64, field: &str, slot: Slot) {
        self.0.next_id.set(self.0.next_id.get().max(id + 1));
        let mut rows = self.0.rows.borrow_mut();
        let mut row = rows.table(model).or_insert_with(id, Row::default);
        row.present = true;
        let slot = Slot {
            loaded: true,
            ..slot
        };
        row.insert(field, slot);
    }

    /// The ids of a model, ascending, without those `new()` made.
    pub fn ids(&self, model: &str) -> Vec<i64> {
        let mut ids = self.all_ids(model);
        ids.retain(|id| *id > 0);
        ids
    }

    /// The ids of a model with those `new()` made, which are negative.
    fn all_ids(&self, model: &str) -> Vec<i64> {
        let rows = self.0.rows.borrow();
        let rows = rows.get(model).into_iter().flat_map(Table::iter);
        rows.filter(|(_, row)| row.present)
            .map(|(id, _)| id)
            .collect()
    }

    /// The host's answer to a method of a model.
    fn answer(&self, model: &str, method: &str) -> Option<&Answer> {
        let answers = &self.0.answers;
        let own = answers.get(format!("{model}.{method}").as_str());
        own.or_else(|| answers.get(method))
    }

    /// The id the next new record gets.
    pub fn next_id(&self) -> i64 {
        self.0.next_id.get()
    }

    /// Give new records no id below this one.
    pub fn number_from(&self, id: i64) {
        self.0.next_id.set(self.0.next_id.get().max(id));
    }

    /// The model of a record, by an id that a new record got.
    pub fn model_of(&self, id: i64) -> Option<String> {
        let rows = self.0.rows.borrow();
        let of = rows.iter().find(|(_, rows)| rows.contains(id));
        of.map(|(model, _)| model.to_owned())
    }

    /// `registry.clear_cache(*names)`: Odoo forgets what its methods gave, for something
    /// of it is about to change.
    pub fn forgets(&self, names: impl IntoIterator<Item = String>) {
        self.0.forgotten.borrow_mut().extend(names);
        if let Some(live) = self.live() {
            live.database().forgets();
        }
    }

    /// `registry.signal_changes()`: the processes of Odoo that keep the same are told, in
    /// the transaction that changes it. Odoo 19 makes these tables when it starts.
    fn signal(&self) -> R<()> {
        let names = self.0.forgotten.take();
        let Some(live) = self.live().filter(|_| !names.is_empty()) else {
            return Ok(());
        };
        let database = live.database();
        for name in names {
            let table = format!("orm_signaling_{name}");
            let there = database.query(&format!(
                "SELECT c.relname::text FROM pg_class c WHERE c.relnamespace = current_schema::regnamespace AND c.relname = {}",
                crate::database::literal(&Value::str(&*table))?
            ))?;
            if !there.rows.is_empty() {
                database.query(&format!("INSERT INTO \"{table}\" DEFAULT VALUES"))?;
            }
        }
        Ok(())
    }

    /// Keep something about a record that is no field, for the host's answers.
    pub fn note(&self, what: &'static str, id: i64, value: Value) {
        self.0.notes.borrow_mut().insert((what, id), value);
    }

    pub fn noted(&self, what: &'static str, id: i64) -> Option<Value> {
        self.0.notes.borrow().get(&(what, id)).cloned()
    }

    /// What was noted of each record.
    pub fn notes_of(&self, what: &str) -> Vec<(i64, Value)> {
        let notes = self.0.notes.borrow();
        let own = notes.iter().filter(|((known, _), _)| *known == what);
        own.map(|((_, id), value)| (*id, value.clone())).collect()
    }

    /// Run one statement of the host's own on the database.
    pub fn ask(&self, sql: &str, parameters: &Value) -> R<Vec<Vec<Value>>> {
        let rows = self.with_live(|live| self.execute(live, sql, parameters))?;
        let value = |row: &Vec<crate::database::Cell>| row.iter().map(|c| c.value()).collect();
        rows.rows.iter().map(value).collect()
    }

    /// A file of Odoo's filestore in base64, as [`Database::file`] gives it.
    pub fn file(&self, name: &str) -> R<Option<String>> {
        self.with_live(|live| live.file(name))
    }

    /// Whether Odoo's filestore is known, as [`Database::has_files`] says.
    pub fn has_files(&self) -> R<bool> {
        self.with_live(|live| live.has_files())
    }

    /// Put a file into Odoo's filestore, as [`Database::keep`] does it.
    pub fn keep_file(&self, name: &str, contents: Option<&[u8]>) -> R<()> {
        self.with_live(|live| live.keep(name, contents))
    }

    /// What `sql` says of the fields of a model in the language of `env`: of each
    /// its rows, whose first column is the name of the field. Odoo asks this for
    /// all fields of a model at once too, and keeps it.
    fn said_of_fields(&self, sql: &'static str, env: &Value, model: &str) -> R<Rc<OfFields>> {
        let language = match env {
            Value::Env(env) => env.context.get(&Value::str("lang")).cloned(),
            _ => None,
        };
        let language = language.filter(Value::truthy).unwrap_or(Value::None);
        let asked = Value::list(vec![language, Value::str(model)]);
        let key = (sql, format!("{asked:?}"));
        if let Some(known) = self.0.of_fields.borrow().get(&key) {
            return Ok(Rc::clone(known));
        }
        let mut all = OfFields::default();
        for mut row in self.ask(sql, &asked)? {
            if let Value::Str(name) = row.remove(0) {
                all.entry(name.to_string()).or_default().push(row);
            }
        }
        let all = Rc::new(all);
        let mut kept = self.0.of_fields.borrow_mut();
        kept.insert(key, Rc::clone(&all));
        Ok(all)
    }

    /// Whether a field of a record has a value, be it a stale one.
    pub fn has(&self, model: &str, id: i64, field: &str) -> bool {
        self.slot(model, id, field).is_some()
    }

    /// Whether what a field of a record has is NULL. `None`: it has nothing.
    pub fn is_null(&self, model: &str, id: i64, field: &str) -> Option<bool> {
        self.slot(model, id, field).map(|slot| !slot.present)
    }

    /// Forget the records `new()` made of a model.
    pub fn forget_new(&self, model: &str) {
        if let Some(rows) = self.0.rows.borrow_mut().get_mut(model) {
            rows.each(..0, |_, mut row| row.clear());
        }
    }

    fn slot(&self, model: &str, id: i64, field: &str) -> Option<Slot> {
        self.0
            .rows
            .borrow()
            .get(model)?
            .get(id)?
            .slot(field)
            .cloned()
    }

    fn put(&self, model: &str, id: i64, field: &str, value: Value) {
        let known = self.0.registry.field(model, field);
        self.put_slot(model, id, field, Slot::of(known, value));
    }

    fn put_slot(&self, model: &str, id: i64, field: &str, slot: Slot) {
        let mut rows = self.0.rows.borrow_mut();
        let row = rows.get_mut(model).and_then(|rows| rows.get_mut(id));
        if let Some(mut row) = row.filter(|row| row.present) {
            row.insert(field, slot);
        }
        drop(rows);
        if let Some(live) = self.live() {
            live.touch(model, id);
        }
    }

    fn known(&self, model: &str, name: &str) -> R<&Field> {
        let registry = &self.0.registry;
        registry.field(model, name).ok_or_else(|| {
            if registry.fields(model).next().is_none() {
                return Exc::not_lowered(format!("{model}.{name}: the registry has no such model"));
            }
            let message = format!("'{model}' object has no attribute '{name}'");
            Exc::new("AttributeError", message)
        })
    }

    /// Run a method that has no arguments: a compiled one, or the host's.
    fn run(&self, ctx: &Ctx, model: &str, id: i64, method: &str, env: &Rc<Env>) -> R {
        self.run_on(ctx, model, vec![id], method, env)
    }

    fn run_on(&self, ctx: &Ctx, model: &str, ids: Vec<i64>, method: &str, env: &Rc<Env>) -> R {
        let (method, given) = with_arguments(method);
        if let Some(method) = ctx.method(model, method) {
            let records = Value::records(model, ids, Rc::clone(env));
            let given = given.map(Value::str);
            return (method.f)(ctx, given.fold(Args::new().pos(records), Args::pos));
        }
        let own = format!("{model}.{method}");
        let answer = self.0.answers.get(own.as_str());
        let answer = answer.ok_or_else(|| Exc::not_lowered(own.as_str()))?;
        let record = Records {
            model: model.into(),
            ids: ids.into(),
            env: Rc::clone(env),
            place: ruff_python_polyfill::codebook::Place::default(),
        };
        answer(self, ctx, &record, Args::new())
    }

    /// Run what `@api.constrains` checks after a change of these fields.
    pub fn validate(
        &self,
        ctx: &Ctx,
        model: &str,
        id: i64,
        names: &[&str],
        env: &Rc<Env>,
    ) -> R<()> {
        // Records that are not stored are not checked.
        if id > 0 {
            // As `_validate_fields` does: a check sees all there is.
            let env = &sudo(env);
            for check in self.0.registry.checks(model, names) {
                self.run(ctx, model, id, check, env)?;
            }
        }
        Ok(())
    }

    fn can_compute(&self, ctx: &Ctx, model: &str, method: &str) -> bool {
        let (method, _) = with_arguments(method);
        ctx.method(model, method).is_some()
            || self
                .0
                .answers
                .contains_key(format!("{model}.{method}").as_str())
    }

    /// What NULL reads as.
    fn empty(field: &Field, env: &Rc<Env>) -> Value {
        match field.kind.as_str() {
            "integer" => Value::Int(0),
            "float" | "monetary" => Value::Float(0.0),
            _ if field.is_relation() => Value::records(&field.comodel, Vec::new(), Rc::clone(env)),
            _ => Value::Bool(false),
        }
    }

    // ── reading ───────────────────────────────────────────────────────────

    fn read(&self, ctx: &Ctx, model: &str, id: i64, name: &str, env: &Rc<Env>) -> R {
        let field = self.known(model, name)?;
        if let Some(live) = self.live() {
            // What is due is computed in place of being fetched.
            if live.is_led_to(model, id) && field.stored && !self.is_due(model, id, name) {
                live.is_read(model, id, name);
            }
            if field.stored && self.may_be_due(live, model, name) {
                self.settle_later(ctx, live, false)?;
            }
            // Odoo fetches a record through the rules of who reads it, so one
            // that is not in memory yet is checked before it is. What has no
            // column is not fetched: its method reads what it needs as it may.
            let known = |store: &Self| {
                let rows = store.0.rows.borrow();
                rows.get(model).is_some_and(|rows| rows.contains(id))
            };
            // One that only came along with another is as good as not there. And nothing is
            // fetched where the field is computed.
            if !env.su && id > 0 && field.stored && !self.is_due(model, id, name) {
                let ask = |ids: Vec<i64>| {
                    let records = Value::records(model, ids, Rc::clone(env));
                    let read = Args::new().pos(Value::str("read"));
                    ops::call_method(ctx, &records, "check_access", read).map(drop)
                };
                if !known(self) {
                    ask(vec![id])?;
                } else if live.came_along(model, id) {
                    // Those that came with it are asked about at once, and it alone
                    // where one of them may not be read or is gone, as Odoo does. The
                    // others are not asked about together again then.
                    let mut all = live.unasked_with(model, id);
                    match ask(all.clone()) {
                        Err(e)
                            if all.len() > 1
                                && matches!(
                                    &*e.kind,
                                    "odoo.exceptions.AccessError" | "odoo.exceptions.MissingError"
                                ) =>
                        {
                            live.apart(model, &all);
                            all.truncate(1);
                            ask(vec![id])?;
                        }
                        said => said?,
                    }
                    live.may_be_read(model, &all);
                }
            }
            if !self.is_there(model, id)? {
                let what = format!(
                    "Record does not exist or has been deleted.\n(Record: {model}({id},), User: {})",
                    self.0.user
                );
                return Err(Exc::new("odoo.exceptions.MissingError", what));
            }
            if field.company_dependent && id > 0 {
                return self.of_company(live, model, id, field, env);
            }
            // What is due is computed first, as in any language.
            if let Some(language) = self
                .other_language(field, env)
                .filter(|_| id > 0 && !self.is_due(model, id, name))
            {
                return self.of_language(ctx, live, (model, id), field, &language, env);
            }
        }
        let Some(created) = self
            .0
            .rows
            .borrow()
            .get(model)
            .and_then(|rows| rows.get(id))
            .filter(|row| row.present)
            .map(|row| row.created)
        else {
            return Err(Exc::not_lowered(format!(
                "{model}({id}) is not loaded, {name} is needed"
            )));
        };
        if env
            .context
            .get(&Value::str("bin_size"))
            .is_some_and(Value::truthy)
        {
            return Err(Exc::not_lowered(
                "reading sizes for the contents of binary fields",
            ));
        }
        self.order_of_linked(ctx, model, id, field, env)?;
        let slot = self.slot(model, id, name);
        let place = |what: &str| (model.to_owned(), id, what.to_owned());
        let running =
            !field.compute.is_empty() && self.0.computing.borrow().contains(&place(&field.compute));
        match slot {
            // Whoever asks while it is computed is told what it was.
            Some(slot) if self.0.relating.borrow().contains(&place(name)) => {
                return Ok(slot.shown(field, env));
            }
            // What has no column has no value until its method assigns one.
            Some(slot) if running && slot.stale() && !field.stored => {
                return Ok(Self::empty(field, env));
            }
            Some(slot)
                if !slot.stale()
                    || running
                    || self.is_marked_later(&slot)
                    || self.0.protected.borrow().contains(&place(name)) =>
            {
                return Ok(slot.shown(field, env));
            }
            None if running || field.stored && self.is_not_given(model, id, name) => {
                return Ok(Self::empty(field, env));
            }
            // What is held is not computed. Without a column nobody knows it any more once
            // everything was forgotten, as after a deletion, and Odoo keeps that.
            None if !field.stored
                && !(field.compute.is_empty() && field.related.is_empty())
                && self.0.protected.borrow().contains(&place(name)) =>
            {
                self.put_slot(model, id, name, Slot::null());
                return Ok(Self::empty(field, env));
            }
            _ => {}
        }
        if id < 0 {
            let (known, form) = {
                let rows = self.0.rows.borrow();
                let row = rows.get(model).and_then(|rows| rows.get(id));
                let known = row.and_then(|row| row.lists.get(name).cloned());
                (known, row.is_some_and(|row| row.form))
            };
            let is_due = known == Some(None);
            if let Some(ids) = known.flatten() {
                return Ok(Value::records(&field.comodel, ids, Rc::clone(env)));
            }
            // One that is computed and that nobody can change is computed for it.
            let computed = !field.compute.is_empty() || !field.related.is_empty();
            let from_origin =
                field.stored && slot.is_none() && !is_due && !(computed && field.readonly);
            if let (true, Some(origin)) = (from_origin, ctx.host.origin(model, id)) {
                return self.of_origin(ctx, (model, id), origin, field, env);
            }
            if form && field.kind == "one2many" && field.stored && !computed {
                self.put_list(model, id, field, Vec::new());
                return Ok(Self::empty(field, env));
            }
        }
        if !field.related.is_empty() {
            // One that is kept is computed through `_compute_field_value` as any other, where
            // a model has its own.
            let own = ctx.method(model, "_compute_field_value");
            let is_due = self.live().is_some() && field.stored && id > 0;
            let Some(method) =
                own.filter(|_| is_due && self.slot(model, id, name).is_some_and(|s| s.stale()))
            else {
                return self.related(ctx, model, id, field, env);
            };
            let env_of = Self::computing_as(field, env);
            self.0.relating.borrow_mut().insert(place(name));
            let of = Value::Field(Rc::new((model.into(), name.into())));
            let asked = Args::new().pos(single(model, id, &env_of)).pos(of);
            let done = (method.f)(ctx, asked);
            self.0.relating.borrow_mut().remove(&place(name));
            done?;
            self.validate(ctx, model, id, &[name], &env_of)?;
            let slot = self.slot(model, id, name).unwrap_or_else(Slot::null);
            return Ok(slot.shown(field, env));
        }
        // One that Odoo computes for a new record is read like any other later.
        // So is what the database is told of every row, since it has the row.
        // And what was forgotten after it was stored.
        let logged = id > 0 && LOG.contains(&name) || {
            let rows = self.0.rows.borrow();
            let row = rows.get(model).and_then(|rows| rows.get(id));
            let slot = row.filter(|row| row.present).and_then(|row| row.get(name));
            slot.is_some_and(|slot| slot.state == State::Cleared)
        };
        let kept = (!created || logged) && field.stored && slot.is_none();
        if let (Some(live), true, false) = (self.live(), kept, field.kind == "one2many") {
            self.fetch(live, model, &[id])?;
            self.load_shown(ctx, live, (model, id), field)?;
            self.load_attached(live, (model, id), field)?;
            if let Some(slot) = self.slot(model, id, name) {
                return Ok(slot.shown(field, env));
            }
        }
        if field.kind == "one2many" && (field.compute.is_empty() || kept) {
            // It is in order since it was read, which Odoo does not look at again.
            // What goes back from a record to what depends on it reads the lists
            // that have no domain.
            let mut in_order = false;
            if let (Some(live), true) = (self.live(), id > 0) {
                let (lines, by) = (&field.comodel, &field.inverse_name);
                let was_read = live.see(model, id, name);
                in_order = (was_read || field.domain.is_none()) && live.is_whole(lines, by, id);
                self.load_lines(live, lines, by, id)?;
                if !was_read && !env.su {
                    let all = self.lines(field, id);
                    let hidden = self.may_not_read(ctx, lines, all, env)?;
                    if !hidden.is_empty() {
                        live.hide(model, id, name, hidden);
                    }
                }
            }
            let known = self.0.complete.as_ref();
            if !created && known.is_some_and(|k| !k.contains(&(model.to_owned(), name.to_owned())))
            {
                return Err(Exc::not_lowered(format!(
                    "not all {name} of {model}({id}) are loaded"
                )));
            }
            // Odoo has the database do all that follows.
            let _asked = self.live().map(Live::asking);
            let mut lines = Vec::new();
            let hidden = self.live().filter(|_| id > 0);
            let hidden = hidden.map_or_else(Vec::new, |live| live.hides(model, id, name));
            for line in self.lines(field, id) {
                if !hidden.contains(&line) && self.in_domain(ctx, model, field, line, env)? {
                    lines.push(line);
                }
            }
            let lines = Value::records(&field.comodel, lines, Rc::clone(env));
            return match &lines {
                // They are read in the order of their model.
                Value::Records(r) if !created && r.ids.len() > 1 => {
                    let ids = self.ordered(ctx, &field.comodel, r, in_order)?;
                    Ok(Value::records(&field.comodel, ids, Rc::clone(env)))
                }
                _ => Ok(lines),
            };
        }
        if !field.compute.is_empty()
            && (created || !field.stored || self.slot(model, id, name).is_some())
        {
            return self.compute(ctx, model, id, name, env);
        }
        if id < 0 && field.is_delegate() {
            return self.new_parent(ctx, model, id, field, env);
        }
        let given = match &field.default {
            None => Some(Self::empty(field, env)),
            Some(Ok(value)) => {
                Some(self.convert_field(ctx, field, &single(model, id, env), &constant(value)?)?)
            }
            Some(Err(_)) => None,
        };
        // What is neither stored nor computed has its default in any record.
        let only_given = !field.stored && field.compute.is_empty() && field.related.is_empty();
        if let (true, Some(value)) = (created || only_given, given) {
            return Ok(value);
        }
        if field.kind == "properties" && !self.has_properties(ctx, model, id, field, env)? {
            return Ok(Value::None);
        }
        // A function gives it, which reads the record itself. So it is for one that is not
        // stored, where nobody said anything of the field.
        if only_given || id < 0 && created {
            let record = single(model, id, env);
            let asked = Args::new().pos(Value::list(vec![Value::str(name)]));
            let defaults = ops::call_method(ctx, &record, "default_get", asked)?;
            let name = Value::str(name);
            if ops::contains(ctx, &defaults, &name)? {
                let value = ops::getitem(ctx, &defaults, &name)?;
                return self.convert_field(ctx, field, &record, &value);
            }
        }
        Err(Exc::not_lowered(if created {
            format!("the default of {model}.{name} was not given")
        } else {
            format!("{model}({id}).{name} is not loaded")
        }))
    }

    /// What a related field has of the record that it leads to.
    fn related(&self, ctx: &Ctx, model: &str, id: i64, field: &Field, env: &Rc<Env>) -> R {
        let Some((last, relations)) = field.related.split_last() else {
            return Ok(Self::empty(field, env));
        };
        // A related field is read as a superuser unless it says otherwise,
        // and what it has is of who asked.
        let mut at = single(model, id, &Self::computing_as(field, env));
        let keep = |value: Value| {
            let value = match value {
                Value::Records(r) if r.env.su != env.su => {
                    Value::records(&r.model, r.ids.to_vec(), Rc::clone(env))
                }
                value => value,
            };
            let value = match value {
                Value::Records(r) if id < 0 && field.kind != "many2one" => {
                    let ids = self.not_stored(field, r.ids.to_vec());
                    Value::records(&r.model, ids, Rc::clone(&r.env))
                }
                value => value,
            };
            if self.live().is_some() && field.stored && id > 0 {
                self.write_unknown(model, id, field);
                self.put(model, id, &field.name, value.clone());
            }
            Ok(value)
        };
        // `related` follows the first record of each relation.
        let first = |of: &Value| ops::slice(of, &Value::None, &Value::Int(1));
        for part in relations {
            at = ops::getitem(ctx, &first(&at)?, &Value::str(part.as_str()))?;
            // Nothing at the end of an empty relation, whatever its model.
            if !at.truthy() {
                return keep(Self::empty(field, env));
            }
        }
        keep(ops::getitem(ctx, &first(&at)?, &Value::str(last.as_str()))?)
    }

    /// A value that Odoo does not know is written, also when it is the same.
    fn is_unknown(live: &Live, model: &str, id: i64, before: Option<&Slot>) -> bool {
        before.is_some_and(Slot::stale) && live.is_led_to(model, id)
    }

    /// The same before what a related field comes to is put.
    fn write_unknown(&self, model: &str, id: i64, field: &Field) {
        let before = self.slot(model, id, &field.name);
        if let Some(live) = self.live().filter(|_| !field.kind.ends_with("2many")) {
            if Self::is_unknown(live, model, id, before.as_ref()) {
                live.changed(model, id);
            }
        }
    }

    /// Odoo asks the database for the records of a many2many in the order of
    /// their model, and what that order reads is computed before: the first
    /// time one that came from the database is read, and then for all records
    /// that were loaded with it.
    fn order_of_linked(
        &self,
        ctx: &Ctx,
        model: &str,
        id: i64,
        field: &Field,
        env: &Rc<Env>,
    ) -> R<()> {
        let Some(live) = self.live() else {
            return Ok(());
        };
        if field.kind != "many2many" || !field.stored || field.relation.is_none() || id <= 0 {
            return Ok(());
        }
        let name = field.name.as_str();
        let from_database = |slot: &Slot| slot.loaded && !slot.stale();
        if !self
            .slot(model, id, name)
            .is_some_and(|s| from_database(&s))
            || live.see(model, id, name)
        {
            return Ok(());
        }
        let others: Vec<i64> = {
            let rows = self.0.rows.borrow();
            let rows = rows.get(model).into_iter().flat_map(|rows| rows.range(1..));
            let loaded = rows.filter(|(_, row)| row.slot(name).is_some_and(from_database));
            loaded.map(|(other, _)| other).collect()
        };
        // Those that Odoo fetches with this one: what was read before stays
        // as it was read then.
        let others: Vec<i64> = others
            .into_iter()
            .filter(|other| *other == id || !live.see(model, *other, name))
            .collect();
        // What failed was not read: a later read orders them again.
        let not_read = || {
            for owner in &others {
                live.unsee(model, *owner, name);
            }
        };
        let order = self.order(ctx, &field.comodel, env);
        let order = order.inspect_err(|_| not_read())?;
        let computed = |by: &str| {
            let by = self.0.registry.field(&field.comodel, by);
            by.is_some_and(|f| f.stored && !(f.compute.is_empty() && f.related.is_empty()))
        };
        let names: Vec<Rc<str>> = order
            .iter()
            .filter(|(by, _)| computed(by))
            .map(|(by, _)| Rc::from(by.as_str()))
            .collect();
        if names.is_empty() {
            return Ok(());
        }
        let ordered = (|| {
            self.flush_fields(ctx, &field.comodel, &names, env)?;
            // They were loaded in the order the database had before that, and
            // Odoo reads them after it.
            for owner in &others {
                if let Some(Value::Records(linked)) =
                    self.slot(model, *owner, name).map(|s| s.value)
                {
                    // As the database orders them, which asks nobody whether
                    // they may be read.
                    let mut all = (*linked).clone();
                    all.env = Rc::new(Env {
                        su: true,
                        ..(*linked.env).clone()
                    });
                    let now = self.ordered(ctx, &field.comodel, &all, false)?;
                    if now[..] != linked.ids[..] {
                        let value = Value::records(&field.comodel, now, Rc::clone(&linked.env));
                        self.put(model, *owner, name, value);
                    }
                }
            }
            Ok(())
        })();
        ordered.inspect_err(|_| not_read())
    }

    /// What a record that is not stored adds to: another such, with the values
    /// that this one has of its fields.
    fn new_parent(&self, ctx: &Ctx, model: &str, id: i64, by: &Field, env: &Rc<Env>) -> R {
        let mut values = Dict::default();
        for field in self.0.registry.inherited(model, &by.name) {
            let slot = self.slot(model, id, &field.name);
            if let Some(slot) = slot.filter(|slot| !slot.stale()) {
                values.insert(Value::str(&*field.name), slot.shown(field, env))?;
            }
        }
        let parent = self.unstored(ctx, &by.comodel, &Value::dict(values), env, &mut Vec::new())?;
        let parent = single(&by.comodel, parent, env);
        self.put(model, id, &by.name, parent.clone());
        Ok(parent)
    }

    /// The records of a one2many: those whose many2one is this one, by id.
    fn lines(&self, field: &Field, id: i64) -> Vec<i64> {
        let rows = self.0.rows.borrow();
        let leads_here = |row: Record<'_, Row, Slot>| match row.slot(&field.inverse_name) {
            Some(Slot {
                value: Value::Records(r),
                ..
            }) => r.ids.first() == Some(&id),
            _ => false,
        };
        let lines = rows.get(&field.comodel).into_iter().flat_map(Table::iter);
        lines
            // One that is stored does not have those that are not.
            .filter(|(line, row)| (id < 0 || *line > 0) && leads_here(*row))
            .map(|(id, _)| id)
            .collect()
    }

    /// Those of some records that the user may not read, where others of their model are
    /// for them to read: Odoo searches for the lines of a list as who reads it.
    fn may_not_read(
        &self,
        ctx: &Ctx,
        model: &str,
        mut ids: Vec<i64>,
        env: &Rc<Env>,
    ) -> R<Vec<i64>> {
        let read = || Args::new().pos(Value::str("read"));
        let none = Value::records(model, Vec::new(), Rc::clone(env));
        if ids.is_empty() || !ops::truth(&ops::call_method(ctx, &none, "has_access", read())?)? {
            return Ok(Vec::new());
        }
        let all = Value::records(model, ids.clone(), Rc::clone(env));
        if let Value::Records(may) = ops::call_method(ctx, &all, "_filtered_access", read())? {
            ids.retain(|id| !may.ids.contains(id));
        }
        Ok(ids)
    }

    /// Whether a line is one of this field of `model`, which can have a domain.
    fn in_domain(
        &self,
        ctx: &Ctx,
        model: &str,
        field: &Field,
        line: i64,
        env: &Rc<Env>,
    ) -> R<bool> {
        match &field.domain {
            None => Ok(true),
            // A method says it, and the database is asked without the rights of anybody.
            Some(Err(domain)) => {
                let known = format!("domain {model}.{}", field.name);
                let Some(answer) = self.0.answers.get(known.as_str()) else {
                    return Err(Exc::not_lowered(format!("the one2many domain {domain}")));
                };
                let env = Rc::new(Env {
                    su: true,
                    ..(**env).clone()
                });
                let Value::Records(none) = Value::records(model, Vec::new(), Rc::clone(&env))
                else {
                    return Err(Exc::not_lowered(known));
                };
                let domain = Args::new().pos(answer(self, ctx, &none, Args::new())?);
                let line = single(&field.comodel, line, &env);
                ops::truth(&ops::call_method(ctx, &line, "filtered_domain", domain)?)
            }
            Some(Ok(leaves)) => {
                for (name, accepted, wanted) in leaves {
                    let value = self.read(ctx, &field.comodel, line, name, env)?;
                    let accepted = accepted.iter().map(constant).collect::<R<Vec<_>>>()?;
                    if accepted.iter().any(|a| a.py_eq(&value)) != *wanted {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
        }
    }

    /// The environment that a field is computed in: Odoo computes one with
    /// `compute_sudo` as a superuser, which a stored or a related field is
    /// unless it says otherwise.
    fn computing_as(field: &Field, env: &Rc<Env>) -> Rc<Env> {
        if env.su || field.own.get("compute_sudo") != Some(&true.into()) {
            return Rc::clone(env);
        }
        Rc::new(Env {
            su: true,
            ..(**env).clone()
        })
    }

    fn compute(&self, ctx: &Ctx, model: &str, id: i64, name: &str, env: &Rc<Env>) -> R {
        let field = self.known(model, name)?;
        if !self.can_compute(ctx, model, &field.compute) {
            return Err(Exc::not_lowered(format!(
                "{model}.{name} is computed by {}",
                field.compute
            )));
        }
        // Everything the method computes is current once it ran.
        let group: Vec<String> = self
            .0
            .registry
            .computed_by(model, &field.compute)
            .map(|(n, _)| n.to_owned())
            .collect();
        let mut batch = vec![id];
        let (method, _) = with_arguments(&field.compute);
        // One that reads itself of another record is computed for each alone: among several
        // that are computed at once the other would have none yet.
        let recursive = field.own.get("recursive") == Some(&true.into());
        if ctx.method(model, method).is_some() && !field.by_context && !recursive {
            // The one that is read comes first, and then the others in the
            // order they came to be due, as Odoo computes them.
            let mut others = self.computed_together(model, id, name, field);
            others.sort_by_key(|other| (self.due_at(model, name, *other), *other));
            batch.extend(others);
            // Those of one `create`, before any of them is stored.
            if let Some((of, new)) = &*self.0.together.borrow() {
                if of == model && new.contains(&id) {
                    let waits = |other: &&i64| {
                        **other != id && self.slot(model, **other, name).is_none_or(|s| s.stale())
                    };
                    batch.extend(new.iter().filter(waits));
                }
            }
        }
        let places = || {
            let ids = batch.iter();
            ids.map(|id| (model.to_owned(), *id, field.compute.clone()))
        };
        self.0.computing.borrow_mut().extend(places());
        let done = {
            let env = Self::computing_as(field, env);
            // Through `_compute_field_value`, where a model has its own: the
            // chatter notes there what a field was before it is computed.
            match ctx.method(model, "_compute_field_value") {
                Some(method) if !batch.iter().any(|id| *id <= 0) => {
                    let records = Value::records(model, batch.clone(), Rc::clone(&env));
                    let of = Value::Field(Rc::new((model.into(), name.into())));
                    (method.f)(ctx, Args::new().pos(records).pos(of))
                }
                _ => self.run_on(ctx, model, batch.clone(), &field.compute, &env),
            }
        };
        for place in places() {
            self.0.computing.borrow_mut().remove(&place);
        }
        let settled = done.and_then(|_| {
            let mut all = batch.iter();
            all.try_for_each(|id| self.computed(ctx, model, *id, field, &group, env))
        });
        if let Err(e) = settled {
            // It is due as before: whoever catches this and goes on meets it
            // again at the next reading, or when everything is written.
            for name in &group {
                if self.known(model, name)?.stored {
                    for id in &batch {
                        self.add_to_compute(model, *id, name);
                    }
                }
            }
            return Err(e);
        }
        let slot = self
            .slot(model, id, name)
            .filter(|s| !s.stale())
            .ok_or_else(|| {
                Exc::new(
                    "ValueError",
                    format!("Compute method failed to assign {model}({id}).{name}"),
                )
            })?;
        if field.by_context {
            for other in &group {
                self.forget(model, id, other);
            }
        }
        Ok(slot.shown(field, env))
    }

    /// What records of these values are stored with, `precompute=True` in Odoo.
    /// It is read from records that are not stored, one for each of the
    /// values and all there together, before there is one that is stored and
    /// before anything checks it.
    fn precomputed(
        &self,
        ctx: &Ctx,
        model: &str,
        of_each: &[Value],
        env: &Rc<Env>,
    ) -> R<Vec<Value>> {
        let mut made = Vec::new();
        let read = self.read_early(ctx, model, of_each, env, &mut made);
        self.0.together.take();
        // Nobody else has seen these records, nor what they add to.
        while let Some((model, id)) = made.pop() {
            for by in self.0.registry.delegates(&model) {
                if let Some(Value::Records(r)) = self.slot(&model, id, &by.name).map(|s| s.value) {
                    let new = r.ids.iter().filter(|id| **id < 0);
                    made.extend(new.map(|id| (Rc::clone(&r.model), *id)));
                }
            }
            if let Some(rows) = self.0.rows.borrow_mut().get_mut(&model) {
                rows.remove(id);
            }
        }
        read
    }

    /// The values of each with what [`Self::precomputed`] reads.
    fn read_early(
        &self,
        ctx: &Ctx,
        model: &str,
        of_each: &[Value],
        env: &Rc<Env>,
        made: &mut Vec<(Rc<str>, i64)>,
    ) -> R<Vec<Value>> {
        let mut waiting = Vec::new();
        for values in of_each {
            let mut all = Dict::default();
            ops::update(&mut all, values)?;
            let fields = self.0.registry.fields(model);
            let mut early: Vec<(usize, &str)> = fields
                .filter(|(name, f)| f.precompute && all.get(&Value::str(*name)).is_none())
                .filter(|(_, f)| !f.related.is_empty() || self.can_compute(ctx, model, &f.compute))
                .map(|(name, f)| (f.place, name))
                .collect();
            early.sort_unstable();
            let id = match early.is_empty() {
                true => None,
                false => Some(self.unstored(ctx, model, values, env, made)?),
            };
            waiting.push((all, early, id));
        }
        let new = waiting.iter().filter_map(|(_, _, id)| *id).collect();
        self.0.together.replace(Some((model.to_owned(), new)));
        let mut done = Vec::new();
        for (mut all, early, id) in waiting {
            for (_, name) in early.iter().filter(|_| id.is_some()) {
                let id = id.unwrap_or_default();
                let mut value = self.read(ctx, model, id, name, env)?;
                // What stands for a stored record is that record.
                if let Value::Records(r) = &value {
                    let of = |id: &i64| ctx.host.origin(&r.model, *id).unwrap_or(*id);
                    let ids = r.ids.iter().map(of).collect();
                    value = Value::records(&r.model, ids, Rc::clone(&r.env));
                }
                all.insert(Value::str(*name), value)?;
            }
            done.push(Value::dict(all));
        }
        Ok(done)
    }

    /// The number of the next record of a model that is not stored.
    fn next_unstored(&self, model: &str) -> i64 {
        let rows = self.0.rows.borrow();
        let first = rows.get(model).and_then(Table::first);
        let id = first.unwrap_or(0).min(0) - 1;
        // One that had this number before is gone.
        self.0.new_ids.borrow_mut().remove(&(model.to_owned(), id));
        id
    }

    /// The record that is not stored and stands for a stored one: always the
    /// same, for in Odoo all of them are equal.
    fn stand_in(&self, model: &str, origin: i64) -> i64 {
        let of = (model.to_owned(), origin);
        if let Some(known) = self.0.stand_ins.borrow().get(&of) {
            let rows = self.0.rows.borrow();
            let row = rows.get(model).and_then(|rows| rows.get(*known));
            if row.is_some_and(|row| row.present && row.origin == Some(origin)) {
                return *known;
            }
        }
        let id = self.next_unstored(model);
        let row = Row {
            origin: Some(origin),
            form: true,
            ..Row::new()
        };
        let mut rows = self.0.rows.borrow_mut();
        rows.table(model).insert(id, row);
        self.0.stand_ins.borrow_mut().insert(of, id);
        id
    }

    /// For each of these records of a relation the one that is not stored and
    /// stands for it.
    fn not_stored(&self, field: &Field, ids: Vec<i64>) -> Vec<i64> {
        let mut ids: Vec<i64> = (ids.into_iter())
            .map(|id| {
                if id > 0 {
                    self.stand_in(&field.comodel, id)
                } else {
                    id
                }
            })
            .collect();
        once(&mut ids);
        ids
    }

    /// `model.new(values, origin, ref)`, as Odoo's own method does it.
    fn new_for(
        &self,
        ctx: &Ctx,
        records: &Records,
        values: &Value,
        origin: Option<i64>,
        reference: Option<Value>,
    ) -> R {
        let model = &*records.model;
        let id = match origin {
            Some(origin) => self.stand_in(model, origin),
            None => {
                let id = self.next_unstored(model);
                let row = Row {
                    reference,
                    form: true,
                    ..Row::new()
                };
                let mut rows = self.0.rows.borrow_mut();
                rows.table(model).insert(id, row);
                id
            }
        };
        let new = single(model, id, &records.env);
        let given = Args::new().pos(values.clone());
        let given = given.kw("validate", Value::Bool(false));
        ops::call_method(ctx, &new, "_update_cache", given)?;
        Ok(new)
    }

    /// `field._update_cache(record, value)`: what a record that is not stored
    /// has, in the format of Odoo's cache.
    fn update_cache(&self, ctx: &Ctx, records: &Records, field: &Field, value: &Value) -> R<()> {
        let (model, name) = (&*records.model, field.name.as_str());
        let relation = |ids| Value::records(&field.comodel, ids, Rc::clone(&records.env));
        for id in records.ids.iter() {
            if *id > 0 {
                return Err(Exc::not_lowered(format!(
                    "the cache of {model}({id}).{name}"
                )));
            }
            if !field.is_relation() {
                let value = match value {
                    Value::None => Self::empty(field, &records.env),
                    value => value.clone(),
                };
                self.put(model, *id, name, value);
                continue;
            }
            let all = match value {
                Value::None | Value::Bool(false) => Vec::new(),
                Value::Tuple(ids) => ids.to_vec(),
                one => vec![one.clone()],
            };
            let number = |id: &Value| match id {
                Value::Int(id) => Ok(*id),
                id => (ctx.host.number_of(&field.comodel, id))
                    .ok_or_else(|| Exc::type_error(format!("the id {id:?}"))),
            };
            let ids = all.iter().map(number).collect::<R<Vec<i64>>>()?;
            if field.kind == "one2many" {
                self.put_lines(model, *id, field, ids, &records.env);
            } else {
                self.put(model, *id, name, relation(ids));
            }
        }
        Ok(())
    }

    /// Give a record that is not stored the lines of a one2many, in this order.
    fn put_lines(&self, model: &str, id: i64, field: &Field, ids: Vec<i64>, env: &Rc<Env>) {
        for line in &ids {
            let of = single(model, id, env);
            self.put(&field.comodel, *line, &field.inverse_name, of);
        }
        self.put_list(model, id, field, ids);
    }

    fn put_list(&self, model: &str, id: i64, field: &Field, ids: Vec<i64>) {
        let mut rows = self.0.rows.borrow_mut();
        let row = rows.get_mut(model).and_then(|rows| rows.get_mut(id));
        if let Some(mut row) = row {
            row.lists.insert(field.name.clone(), Some(ids));
        }
    }

    /// A record goes from the one2many fields of a form that its many2one led
    /// to and comes to those that it leads to now, `_remove_inverses` and
    /// `_update_inverses`.
    fn moves_between(
        &self,
        ctx: &Ctx,
        (model, id): (&str, i64),
        name: &str,
        (from, to): (&[i64], &[i64]),
        env: &Rc<Env>,
    ) -> R<()> {
        let is_form = |owner: &str, id: i64| {
            let rows = self.0.rows.borrow();
            let row = rows.get(owner).and_then(|rows| rows.get(id));
            row.is_some_and(|row| row.form)
        };
        for (owner, list) in self.0.registry.backwards(model, name) {
            let field = self.known(owner, list)?;
            let known = |of: i64| {
                let rows = self.0.rows.borrow();
                let row = rows.get(owner).and_then(|rows| rows.get(of));
                row.and_then(|row| row.lists.get(list).cloned())
            };
            for of in from.iter().filter(|of| is_form(owner, **of)) {
                if let Some(mut ids) = known(*of).flatten() {
                    ids.retain(|other| *other != id);
                    self.put_list(owner, *of, field, ids);
                }
            }
            for of in to.iter().filter(|of| is_form(owner, **of)) {
                let known = known(*of);
                // One that is to be computed stays so: a list with nothing but
                // this record in it would be taken for all of it.
                if known != Some(None) && self.in_domain(ctx, owner, field, id, env)? {
                    let mut ids = known.flatten().unwrap_or_default();
                    ids.push(id);
                    once(&mut ids);
                    self.put_list(owner, *of, field, ids);
                }
            }
        }
        Ok(())
    }

    /// What a record that is not stored has of the one that it stands for,
    /// which it keeps: a relation to several leads to such records as well.
    fn of_origin(
        &self,
        ctx: &Ctx,
        (model, id): (&str, i64),
        origin: i64,
        field: &Field,
        env: &Rc<Env>,
    ) -> R {
        let value = self.read(ctx, model, origin, &field.name, env)?;
        let Value::Records(there) = &value else {
            self.put(model, id, &field.name, value.clone());
            return Ok(value);
        };
        if field.kind == "many2one" {
            self.put(model, id, &field.name, value.clone());
            return Ok(value);
        }
        let ids = self.not_stored(field, there.ids.to_vec());
        let value = Value::records(&field.comodel, ids.clone(), Rc::clone(env));
        match &*field.kind {
            "one2many" => self.put_lines(model, id, field, ids, env),
            _ => self.put(model, id, &field.name, value.clone()),
        }
        Ok(value)
    }

    /// `model.new(values)`: a record that is not stored, and its lines. All of
    /// them are added to `made`.
    fn unstored(
        &self,
        ctx: &Ctx,
        model: &str,
        values: &Value,
        env: &Rc<Env>,
        made: &mut Vec<(Rc<str>, i64)>,
    ) -> R<i64> {
        let id = self.next_unstored(model);
        self.0.rows.borrow_mut().table(model).insert(id, Row::new());
        made.push((model.into(), id));
        let (plain, lists) = self.split(model, values)?;
        let one = single(model, id, env);
        for (name, value) in self.in_order(ctx, model, &plain)?.1 {
            let value = self.convert(ctx, &one, &name, &value)?;
            self.put(model, id, &name, value);
        }
        for (name, commands) in lists {
            if !commands.truthy() {
                continue;
            }
            let field = self.known(model, &name)?;
            for command in iter(&commands)?.collect()? {
                match &*parts(&command)? {
                    [Value::Int(0), _, values] => {
                        let mut line = Dict::default();
                        ops::update(&mut line, values)?;
                        line.insert(Value::str(&*field.inverse_name), one.clone())?;
                        self.unstored(ctx, &field.comodel, &Value::dict(line), env, made)?;
                    }
                    _ => {
                        return Err(Exc::not_lowered(format!(
                            "the command {command:?} for {model}.{name}"
                        )))
                    }
                }
            }
        }
        Ok(id)
    }

    /// Beside a record, the others that Odoo computes in the same call: for a
    /// stored field all that wait for it, and for any other field the new ones
    /// without a value. What a method assigns to one of them can depend on
    /// another's being computed as well.
    fn computed_together(&self, model: &str, id: i64, name: &str, field: &Field) -> Vec<i64> {
        let rows = self.0.rows.borrow();
        // That one was computed with another line shows where the chatter asks for it later,
        // and it was not computed again meanwhile.
        if !field.stored && id > 0 && field.own.contains_key("tracking") {
            let has_none = |other: &i64| {
                let row = rows.get(model).and_then(|rows| rows.get(*other));
                row.is_some_and(|row| row.present && row.slot(name).is_none_or(Slot::stale))
            };
            let with = self.0.written_with.borrow();
            let with = with
                .as_ref()
                .filter(|(of, all)| of == model && all.contains(&id));
            let all = with.into_iter().flat_map(|(_, all)| all);
            return all
                .copied()
                .filter(|other| *other != id && has_none(other))
                .collect();
        }
        let is_new = |id: &i64| rows.get(model)?.get(*id).map(|row| row.made);
        if id < 0 || !field.stored && is_new(&id) != Some(true) {
            return Vec::new();
        }
        let is_held = |id: i64| {
            let place = |what: &str| (model.to_owned(), id, what.to_owned());
            self.0.protected.borrow().contains(&place(name))
                || self.0.computing.borrow().contains(&place(&field.compute))
        };
        let others = rows.get(model).into_iter().flat_map(|rows| rows.range(1..));
        others
            .filter(|(other, row)| *other != id && row.present)
            .filter(|(_, row)| match row.slot(name) {
                Some(slot) if self.is_marked_later(slot) => false,
                Some(slot) => slot.stale() && (field.stored || row.made),
                None => row.created || row.made && !field.stored,
            })
            .map(|(other, _)| other)
            .filter(|other| !is_held(*other))
            .collect()
    }

    /// Settle the fields of a record that a method just computed.
    fn computed(
        &self,
        ctx: &Ctx,
        model: &str,
        id: i64,
        field: &Field,
        group: &[String],
        env: &Rc<Env>,
    ) -> R<()> {
        for other in group {
            let slot = self.slot(model, id, other);
            if slot.as_ref().is_some_and(|s| !s.stale()) {
                continue;
            }
            // A stored field may be left as it was; any other must be assigned.
            if self.known(model, other)?.stored {
                let kept = Slot {
                    state: State::Current,
                    loaded: false,
                    ..slot.unwrap_or_else(|| {
                        let field = self.0.registry.field(model, other);
                        match field.filter(|f| f.precompute) {
                            Some(f) => Slot::of(Some(f), Self::empty(f, &Rc::default())),
                            None => Slot::null(),
                        }
                    })
                };
                self.put_slot(model, id, other, kept);
            }
        }
        if field.stored {
            let group: Vec<&str> = group.iter().map(String::as_str).collect();
            self.validate(ctx, model, id, &group, env)?;
        }
        Ok(())
    }

    fn forget(&self, model: &str, id: i64, field: &str) {
        let mut rows = self.0.rows.borrow_mut();
        let row = rows.get_mut(model).and_then(|rows| rows.get_mut(id));
        if let Some(slot) = row.and_then(|row| row.into_value(field)) {
            slot.clear();
        }
    }

    // ── invalidation ──────────────────────────────────────────────────────

    /// The ids at the end of a path, from what is stored. A value not there
    /// yet leads nowhere: whatever read it would have made it.
    fn walk(&self, model: &str, id: i64, path: &[String]) -> (String, BTreeSet<i64>) {
        let mut at = (model.to_owned(), BTreeSet::from([id]));
        for part in path {
            let Some(field) = self.0.registry.field(&at.0, part) else {
                return (String::new(), BTreeSet::new());
            };
            let mut next = BTreeSet::new();
            for id in &at.1 {
                if let Some(Slot {
                    value: Value::Records(r),
                    ..
                }) = self.slot(&at.0, *id, part)
                {
                    next.extend(r.ids.iter().copied());
                } else if !field.related.is_empty() {
                    next.extend(self.walk(&at.0, *id, &field.related).1);
                } else if field.kind == "one2many" {
                    next.extend(self.lines(field, *id));
                }
            }
            at = (field.comodel.clone(), next);
        }
        at
    }

    /// Whether a path leads from a record to `id`, by what [`Self::walk`]
    /// would find, without building what it finds.
    fn reaches(&self, model: &str, from: i64, path: &[String], id: i64) -> bool {
        let Some((part, rest)) = path.split_first() else {
            return from == id;
        };
        let Some(field) = self.0.registry.field(model, part) else {
            return false;
        };
        let next = {
            let rows = self.0.rows.borrow();
            let slot = rows
                .get(model)
                .and_then(|rows| rows.get(from))
                .and_then(|row| row.slot(part));
            match slot {
                Some(Slot {
                    value: Value::Records(r),
                    ..
                }) => {
                    if rest.is_empty() {
                        return r.ids.contains(&id);
                    }
                    Some(r.ids.to_vec())
                }
                _ => None,
            }
        };
        match next {
            Some(ids) => ids
                .into_iter()
                .any(|next| self.reaches(&field.comodel, next, rest, id)),
            // A relation that is not stored as such: the long way.
            None => self.walk(model, from, path).1.contains(&id),
        }
    }

    fn is_not_given(&self, model: &str, id: i64, name: &str) -> bool {
        let rows = self.0.rows.borrow();
        let row = rows.get(model).and_then(|rows| rows.get(id));
        let given = row.and_then(|row| row.own().given.as_ref());
        given.is_some_and(|given| !given.iter().any(|n| **n == *name))
    }

    /// Say which fields a new record is being given, or that it has them.
    fn giving(&self, model: &str, id: i64, given: Option<Rc<[Rc<str>]>>) {
        let mut rows = self.0.rows.borrow_mut();
        if let Some(mut row) = rows.get_mut(model).and_then(|rows| rows.get_mut(id)) {
            row.given = given;
        }
    }

    fn is_new(&self, model: &str, id: i64) -> bool {
        let rows = self.0.rows.borrow();
        let row = rows.get(model).and_then(|rows| rows.get(id));
        row.is_some_and(|row| row.created)
    }

    /// Mark everything that depends on a field of a record, through fields that
    /// have no value or are held as they are too.
    pub fn changed(&self, model: &str, id: i64, name: &str) {
        self.all_changed(model, id, &[name]);
    }

    /// The same for some fields that change together.
    fn all_changed(&self, model: &str, id: i64, names: &[&str]) {
        names
            .iter()
            .for_each(|name| self.mark_after(model, id, name));
        self.give_turns(model, names);
    }

    /// What a change that is made now holds as it is: the fields that are
    /// protected and the methods that are computing.
    pub(crate) fn held_now(&self) -> Rc<HashSet<Place>> {
        let (protected, computing) = (&self.0.protected, &self.0.computing);
        let at = (protected.changes.get(), computing.changes.get());
        if let Some((of, held)) = &*self.0.held_now.borrow() {
            if *of == at {
                return Rc::clone(held);
            }
        }
        let mut held = protected.borrow().clone();
        held.extend(computing.borrow().iter().cloned());
        let held = Rc::new(held);
        self.0.held_now.replace(Some((at, Rc::clone(&held))));
        held
    }

    /// The same for several records that change together, as when they are
    /// deleted. Odoo goes through what depends on their fields once for all
    /// of them: what is due by one way is marked on every record before what
    /// is due by the next way is marked on any.
    fn all_changed_together(&self, model: &str, ids: &[i64], names: &[&str]) {
        if let Some(triggers) = self.0.triggers {
            // In the order in which the model defines its fields.
            let mut defined = names.to_vec();
            defined.sort_by_key(|name| self.0.registry.field(model, name).map(|f| f.place));
            let held = Held::default();
            for ((due_model, due), way) in triggers.branches(model, &defined) {
                let Some(field) = self.0.registry.field(&due_model, &due) else {
                    continue;
                };
                // From the record that is due to the one that changed.
                let path = way.iter().rev().map(|(_, by)| by.clone()).collect();
                let dependent = Dependent {
                    model: due_model,
                    field: due,
                    path,
                };
                if !field.stored || (field.compute.is_empty() && field.related.is_empty()) {
                    continue;
                }
                self.tell(&dependent, ids, model, &mut HashSet::new(), &held);
            }
        }
        // And whatever that left out, record by record.
        for id in ids {
            names
                .iter()
                .for_each(|name| self.mark_after(model, *id, name));
        }
        self.give_turns(model, names);
    }

    /// Mark what depends on a field of a record. It has no turn yet.
    fn mark_after(&self, model: &str, id: i64, name: &str) {
        self.mark_for(model, id, model, id, name);
    }

    /// The same for a field that changed because one of the record `by` did.
    fn mark_for(&self, of: &str, by: i64, model: &str, id: i64, name: &str) {
        if let Some(joint) = &mut *self.0.joint.borrow_mut() {
            if joint.model == of && joint.ids.contains(&by) {
                let known =
                    |((m, n), _): &&mut ((String, String), Vec<i64>)| m == model && n == name;
                match joint.changed.iter_mut().find(known) {
                    Some((_, ids)) if ids.contains(&id) => {}
                    Some((_, ids)) => ids.push(id),
                    None => {
                        let field = (model.to_owned(), name.to_owned());
                        joint.changed.push((field, vec![id]));
                    }
                }
                return;
            }
        }
        self.mark_all_after(model, &[id], name, &Held::default());
    }

    /// The same for records that changed together.
    fn mark_all_after(&self, model: &str, ids: &[i64], name: &str, held: &Held) {
        // A write that modifies relations looks for all that depends on them
        // before it marks any of it, `modified(..., before=True)`: what this
        // write makes due is not computed by the searches for the rest.
        let began = self.0.writing.borrow();
        let began = began.as_ref().filter(|(of, _)| of == model);
        let since = began.map(|(_, stamp)| *stamp);
        let since = since.filter(|_| self.is_modifying_relations(model, name));
        let before = self.0.since.replace(since);
        // In the order in which Odoo goes through what depends on the field:
        // way by way, and on every record that a way leads to.
        for dependent in self.ways(model, name).iter() {
            self.tell(dependent, ids, model, &mut HashSet::new(), held);
        }
        // And whatever that left out: what depends on the field itself, for
        // all the records at once, and then what depends on that.
        let mut seen = HashSet::new();
        for dependent in self.0.registry.dependents(model, name) {
            for place in self.tell(dependent, ids, model, &mut seen, held) {
                self.spread(&mut seen, place, held);
            }
        }
        self.0.since.set(before);
    }

    /// Do something to several records of a model, and tell what depends on
    /// the fields that it changes of them once it is done, for all of them at
    /// once: Odoo calls `modified` on the records that a `create` made or a
    /// `write` was given, not on each. `joins` is given a record to say that
    /// it is one of them. When they were made here, their fields are held as
    /// they are meanwhile, as `create` protects what it was given.
    fn told_together<T>(
        &self,
        model: &str,
        made: bool,
        work: impl FnOnce(&dyn Fn(i64)) -> R<T>,
    ) -> R<T> {
        let joint = Joint {
            model: model.to_owned(),
            ..Joint::default()
        };
        let before = self.0.joint.replace(Some(joint));
        let joins = |id: i64| {
            if let Some(joint) = &mut *self.0.joint.borrow_mut() {
                joint.ids.push(id);
            }
        };
        let done = work(&joins);
        let joint = self.0.joint.replace(before).unwrap_or_default();
        let held = match made {
            true => {
                let own = joint.changed.iter().filter(|((of, _), _)| of == model);
                let places = own.flat_map(|((_, name), ids)| {
                    ids.iter().map(|id| (model.to_owned(), *id, name.clone()))
                });
                Held(vec![Rc::new(places.collect())])
            }
            false => Held::default(),
        };
        for ((of, name), ids) in &joint.changed {
            self.mark_all_after(of, ids, name, &held);
        }
        let own = joint.changed.iter().filter(|((of, _), _)| of == model);
        let names: Vec<&str> = own.map(|((_, name), _)| &**name).collect();
        if !names.is_empty() {
            self.give_turns(model, &names);
        }
        done
    }

    /// Whether the model that a relation leads to has a one2many, without a
    /// domain, that reads the relation back.
    fn is_read_back(&self, model: &str, part: &str, field: &Field) -> bool {
        let key = (model.to_owned(), part.to_owned());
        if let Some(known) = self.0.read_back.borrow().get(&key) {
            return *known;
        }
        let read_back = self
            .0
            .registry
            .backwards(model, part)
            .any(|(owner, lines)| {
                let lines = self.0.registry.field(owner, lines);
                owner == field.comodel && lines.is_some_and(|lines| lines.domain.is_none())
            });
        self.0.read_back.borrow_mut().insert(key, read_back);
        read_back
    }

    /// The stored fields that a change of a field makes due, each with the
    /// relations that lead from it back to what changed, in Odoo's order.
    fn ways(&self, model: &str, name: &str) -> Rc<Vec<Dependent>> {
        let Some(triggers) = self.0.triggers else {
            return Rc::default();
        };
        let key = (model.to_owned(), name.to_owned());
        if let Some(known) = self.0.ways.borrow().get(&key) {
            return Rc::clone(known);
        }
        let mut ways = Vec::new();
        for ((due_model, due), way) in triggers.branches(model, &[name]) {
            let computed = self
                .0
                .registry
                .field(&due_model, &due)
                .is_some_and(|field| {
                    field.stored && !(field.compute.is_empty() && field.related.is_empty())
                });
            if computed {
                ways.push(Dependent {
                    model: due_model,
                    field: due,
                    path: way.iter().rev().map(|(_, by)| by.clone()).collect(),
                });
            }
        }
        let ways = Rc::new(ways);
        self.0.ways.borrow_mut().insert(key, Rc::clone(&ways));
        ways
    }

    /// `Registry.is_modifying_relations`.
    fn is_modifying_relations(&self, model: &str, name: &str) -> bool {
        let key = (model.to_owned(), name.to_owned());
        if let Some(known) = self.0.modifying.borrow().get(&key) {
            return *known;
        }
        let is_relation = |model: &str, name: &str| {
            let field = self.0.registry.field(model, name);
            field.is_some_and(Field::is_relation)
        };
        let triggers = self.0.triggers.iter();
        let mut after = triggers.flat_map(|triggers| triggers.after(model, name));
        let modifying =
            is_relation(model, name) || after.any(|(model, name)| is_relation(model, name));
        self.0.modifying.borrow_mut().insert(key, modifying);
        modifying
    }

    /// The order in which Odoo marks what is due after a change of these fields.
    fn places_after(&self, model: &str, names: &[&str]) -> Rc<Places> {
        let Some(triggers) = self.0.triggers.filter(|_| !names.is_empty()) else {
            return Rc::default();
        };
        let of = [&model].into_iter().chain(names);
        let of: Vec<String> = of.map(|name| (*name).to_owned()).collect();
        if let Some(known) = self.0.places.borrow().get(&of) {
            return Rc::clone(known);
        }
        let mut relations = names.to_vec();
        relations.retain(|name| self.is_modifying_relations(model, name));
        let places = Rc::new(triggers.places(model, &relations, names));
        let known = Rc::clone(&places);
        self.0.places.borrow_mut().insert(of, known);
        places
    }

    /// Put what was marked behind what is due already, in the order that Odoo
    /// marks it in after a change of these fields.
    fn give_turns(&self, model: &str, names: &[&str]) {
        let is_later = self.live().is_some_and(Live::has_later);
        if is_later || self.0.marked.borrow().len() > 1 {
            let places = self.places_after(model, names);
            if is_later {
                let mut deferred = self.0.deferred.borrow_mut();
                let behind = deferred.values().max().map_or(0, |last| last + 1);
                for (id, place) in places.iter() {
                    deferred.entry(id.clone()).or_insert(behind + place);
                }
            }
            self.turns_by(&places);
        } else {
            self.turns_by(&Places::default());
        }
    }

    /// The same, where the order is known.
    fn turns_by(&self, places: &Places) {
        let mut marked = self.0.marked.take();
        marked.sort_by_cached_key(|(model, _, name)| {
            let place = places.get(&(model.clone(), name.clone()));
            let field = self.0.registry.field(model, name);
            (place.copied().unwrap_or(usize::MAX), field.map(|f| f.place))
        });
        let mut due = self.0.due.borrow_mut();
        for (model, id, name) in marked {
            let field = (model, name);
            let ids = due.get(&field).map(|(_, ids)| ids);
            // One that was computed on all records in between is new.
            let mut known = ids.into_iter().flatten();
            if !known.any(|other| *other != id && self.is_due(&field.0, *other, &field.1)) {
                self.0.turns.set(self.0.turns.get() + 1);
                due.insert(field.clone(), (self.0.turns.get(), Vec::new()));
            }
            // What was computed and is due again comes after the others, as
            // in Odoo's ordered set of what is to be computed.
            if let Some((_, ids)) = due.get_mut(&field) {
                ids.retain(|other| *other != id);
                ids.push(id);
            }
        }
    }

    /// Whether a stored field is still to be computed on a record.
    fn is_due(&self, model: &str, id: i64, name: &str) -> bool {
        let rows = self.0.rows.borrow();
        let row = rows.get(model).and_then(|rows| rows.get(id));
        row.is_some_and(|row| row.present && row.slot(name).map_or(row.created, Slot::stale))
    }

    /// Give what a new record was not given its turn to be computed.
    fn begin_turns(&self, model: &str, id: i64) {
        let names: Vec<&str> = self
            .0
            .registry
            .fields(model)
            .map(|(name, _)| name)
            .collect();
        for (name, field) in self.0.registry.fields(model) {
            let is_computed = !field.compute.is_empty() || !field.related.is_empty();
            if field.stored && is_computed && self.is_due(model, id, name) {
                let place = (model.to_owned(), id, name.to_owned());
                self.0.marked.borrow_mut().push(place);
            }
        }
        self.give_turns(model, &names);
    }

    /// Tell what depends on a place, and what depends on that. `held` is what
    /// was held as it is when the change was made, if that was earlier: it
    /// stays so at every step from there.
    fn spread(&self, seen: &mut HashSet<Place>, from: Place, held: &Held) {
        let mut queue = vec![from];
        while let Some((model, id, name)) = queue.pop() {
            for dependent in self.0.registry.dependents(&model, &name) {
                queue.extend(self.tell(dependent, &[id], &model, seen, held));
            }
        }
    }

    /// Tell one field that depends on records of `model` that they changed,
    /// and answer where that was.
    fn tell(
        &self,
        dependent: &Dependent,
        ids: &[i64],
        model: &str,
        seen: &mut HashSet<Place>,
        held: &Held,
    ) -> Vec<Place> {
        let Some(field) = self.0.registry.field(&dependent.model, &dependent.field) else {
            return Vec::new();
        };
        if let (Some(live), true, false) = (self.live(), field.stored, dependent.path.is_empty()) {
            for id in ids {
                if *id > 0 && !self.is_new(model, *id) {
                    self.load_dependents(live, dependent, *id, held);
                }
            }
        }
        self.mark(dependent, field, ids, seen, held)
    }

    /// Mark a field to be computed again on the records that lead to these,
    /// and answer where that was.
    fn mark(
        &self,
        dependent: &Dependent,
        field: &Field,
        ids: &[i64],
        seen: &mut HashSet<Place>,
        held: &Held,
    ) -> Vec<Place> {
        // Without a path the record itself depends on its field.
        let others = if dependent.path.is_empty() {
            ids.to_vec()
        } else {
            // In the order in which the relations lead back to them, as Odoo
            // comes to them; then any that only the forward walk finds.
            let mut others = self.all_ids(&dependent.model);
            let back = self.led_from(dependent, ids);
            others.sort_by_key(|other| {
                back.iter()
                    .position(|led| led == other)
                    .unwrap_or(usize::MAX)
            });
            others
        };
        let is_led = |other: &i64| {
            let place = (dependent.model.clone(), *other, dependent.field.clone());
            let leads = |id: &i64| self.reaches(&dependent.model, *other, &dependent.path, *id);
            !seen.contains(&place) && ids.iter().any(leads)
        };
        let others = others.into_iter().filter(is_led).collect();
        self.mark_on(dependent, field, others, seen, held)
    }

    /// Mark a field to be computed again on these records, except where it is
    /// held, and answer where that was.
    fn mark_on(
        &self,
        dependent: &Dependent,
        field: &Field,
        others: Vec<i64>,
        seen: &mut HashSet<Place>,
        held: &Held,
    ) -> Vec<Place> {
        let mut marked = Vec::new();
        for other in others {
            let place = (dependent.model.clone(), other, dependent.field.clone());
            let running = (place.0.clone(), other, field.compute.clone());
            if seen.contains(&place) {
                continue;
            }
            if !self.0.protected.borrow().contains(&place)
                && !self.0.computing.borrow().contains(&running)
                && !held.holds(&place, &running)
            {
                self.add_to_compute(&place.0, other, &place.2);
            }
            seen.insert(place.clone());
            marked.push(place);
        }
        marked
    }

    /// The records that the path of a dependent field leads from to `ids`, in
    /// the order in which going back relation by relation comes to them, each
    /// record where it is first come to. A relation that the other model has
    /// no field for is searched for all the records at once, and that is by
    /// id.
    fn led_from(&self, dependent: &Dependent, ids: &[i64]) -> Vec<i64> {
        // The model that each part of the path is a field of.
        let mut models = vec![dependent.model.clone()];
        for part in &dependent.path {
            let owner = &models[models.len() - 1];
            let Some(field) = self.0.registry.field(owner, part) else {
                return Vec::new();
            };
            models.push(field.comodel.clone());
        }
        let mut at = ids.to_vec();
        for (part, model) in dependent.path.iter().zip(&models).rev() {
            let Some(field) = self.0.registry.field(model, part) else {
                return Vec::new();
            };
            let is_lines = field.kind == "one2many" && field.related.is_empty();
            // A one2many of the other model that reads the relation back,
            // which Odoo reads in place of searching.
            let read_back = self.is_read_back(model, part, field);
            let is_searched = !is_lines && !read_back;
            if is_searched && self.0.registry.mirrors(model, field).is_empty() {
                // Odoo's one search for all of them, `order='id'`.
                let part = std::slice::from_ref(part);
                let leads =
                    |other: &i64| at.iter().any(|led| self.reaches(model, *other, part, *led));
                at = self.all_ids(model).into_iter().filter(leads).collect();
                continue;
            }
            let mut before = Vec::new();
            for led in &at {
                let from = if is_lines {
                    // The one that the line belongs to.
                    match self.slot(&field.comodel, *led, &field.inverse_name) {
                        Some(Slot {
                            value: Value::Records(r),
                            ..
                        }) => r.ids.to_vec(),
                        _ => Vec::new(),
                    }
                } else {
                    let leads = |other: &i64| {
                        let part = std::slice::from_ref(part);
                        self.reaches(model, *other, part, *led)
                    };
                    // Through a many2many Odoo reads the other side, in the
                    // order that side has its records in.
                    let mirrors = self.0.registry.mirrors(model, field);
                    let other_side = mirrors.into_iter().find_map(|mirror| {
                        match self.slot(&field.comodel, *led, mirror) {
                            Some(slot) if !slot.stale() => match slot.value {
                                Value::Records(r) => Some(r.ids.to_vec()),
                                _ => None,
                            },
                            _ => None,
                        }
                    });
                    let mut from: Vec<i64> = other_side.unwrap_or_default();
                    from.retain(&leads);
                    let rest = self.all_ids(model).into_iter().filter(leads);
                    for other in rest.collect::<Vec<i64>>() {
                        if !from.contains(&other) {
                            from.push(other);
                        }
                    }
                    from
                };
                for other in from {
                    if !before.contains(&other) {
                        before.push(other);
                    }
                }
            }
            at = before;
        }
        at
    }

    /// `env.add_to_compute(field, record)`: compute it again, and nothing that
    /// depends on it unless it changes.
    pub fn add_to_compute(&self, model: &str, id: i64, field: &str) {
        self.load_to_compute(model, id, field);
        let mut rows = self.0.rows.borrow_mut();
        let mut row = rows.get_mut(model).and_then(|rows| rows.get_mut(id));
        if let Some(list) = row.as_mut().and_then(|row| row.lists.get_mut(field)) {
            *list = None;
        }
        if let Some(slot) = row.and_then(|row| row.into_value(field)) {
            if slot.state == State::Current {
                slot.state = State::Stale;
                self.0.stamps.set(self.0.stamps.get() + 1);
                slot.marked = self.0.stamps.get();
                let place = (model.to_owned(), id, field.to_owned());
                self.0.marked.borrow_mut().push(place);
            }
        }
    }

    /// `env.remove_to_compute(field, record)`: it has the value that it had, or
    /// what the database says when that is not known here.
    fn remove_to_compute(&self, model: &str, id: i64, name: &str) -> R<()> {
        self.known(model, name)?;
        if !self.is_due(model, id, name) {
            return Ok(());
        }
        let mut rows = self.0.rows.borrow_mut();
        if let Some(mut row) = rows.get_mut(model).and_then(|rows| rows.get_mut(id)) {
            let slot = row.or_insert_with(name, Slot::null);
            slot.state = match slot.state {
                State::Due => State::Cleared,
                _ => State::Current,
            };
        }
        drop(rows);
        if let Some(live) = self.live() {
            live.touch(model, id);
        }
        Ok(())
    }

    // ── writing ───────────────────────────────────────────────────────────

    /// A value as the field keeps it.
    pub fn convert(&self, ctx: &Ctx, record: &Value, name: &str, value: &Value) -> R {
        let Value::Records(r) = record else {
            return Err(Exc::type_error("convert() takes a record"));
        };
        self.convert_field(ctx, self.known(&r.model, name)?, record, value)
    }

    /// The same for a field of the record's model. What its class makes of the
    /// value is Odoo's own code; what a relation leads to is kept as records.
    fn convert_field(&self, ctx: &Ctx, field: &Field, record: &Value, value: &Value) -> R {
        let Value::Records(r) = record else {
            return Err(Exc::type_error("convert() takes a record"));
        };
        let name = field.name.as_str();
        let new = r.ids.first().is_some_and(|id| *id < 0) && field.kind == "many2many";
        // One that is not stored leads to others that are not.
        let there = |ids| {
            if new {
                self.not_stored(field, ids)
            } else {
                ids
            }
        };
        let relation = |ids| Value::records(&field.comodel, there(ids), Rc::clone(&r.env));
        Ok(match (field.kind.as_str(), value) {
            ("many2one", Value::Int(id)) => relation(vec![*id]),
            ("many2one", Value::Instance(_)) if let Some(id) = number_of(value) => {
                relation(vec![id])
            }
            ("many2one", Value::Records(v)) if *v.model != *field.comodel || v.ids.len() > 1 => {
                let what = ruff_python_polyfill::format::repr(value);
                let why = format!("Wrong value for {}.{name}: {what}", r.model);
                return Err(Exc::new("ValueError", why));
            }
            ("many2one" | "many2many", Value::Records(v)) if *v.model == *field.comodel => {
                relation(v.ids.to_vec())
            }
            // Without a command it stays as it is.
            ("many2many", Value::List(commands)) => {
                let mut ids = Vec::new();
                if let [id] = &*r.ids {
                    if let Some(Slot {
                        value: Value::Records(now),
                        ..
                    }) = self.slot(&r.model, *id, name)
                    {
                        ids = there(now.ids.to_vec());
                    }
                }
                for command in commands.borrow().iter() {
                    // An id alone is added.
                    if let Value::Int(id) = command {
                        ids.extend(there(vec![*id]));
                        once(&mut ids);
                        continue;
                    }
                    // Whichever of the two a command names, it means the one
                    // that is there.
                    apply(&mut ids, command, &there)?;
                }
                relation(ids)
            }
            ("many2one" | "many2many", v) if !v.truthy() => relation(Vec::new()),
            ("many2one" | "many2many", v) => {
                return Err(Exc::not_lowered(format!(
                    "a '{}' for {}.{name}, a {}",
                    v.type_name(),
                    r.model,
                    field.kind
                )))
            }
            // Its class makes bytes of it, which nothing here writes.
            ("binary", Value::None) => Value::Bool(false),
            ("binary", v) => v.clone(),
            (_, v) => {
                let field = Value::Field(Rc::new((Rc::clone(&r.model), name.into())));
                let args = |value| Args::new().pos(value).pos(record.clone());
                let kept = ops::call_method(ctx, &field, "convert_to_cache", args(v.clone()))?;
                ops::call_method(ctx, &field, "convert_to_record", args(kept))?
            }
        })
    }

    /// Whether a field of a record is computed or protected now.
    fn is_held(&self, model: &str, id: i64, name: &str) -> bool {
        let compute = self
            .0
            .registry
            .field(model, name)
            .map(|f| f.compute.clone());
        let place = |what: String| (model.to_owned(), id, what);
        self.0.protected.borrow().contains(&place(name.to_owned()))
            || compute
                .is_some_and(|c| !c.is_empty() && self.0.computing.borrow().contains(&place(c)))
    }

    fn assign(
        &self,
        ctx: &Ctx,
        model: &str,
        id: i64,
        name: &str,
        value: &Value,
        env: &Rc<Env>,
    ) -> R<()> {
        self.assign_one(ctx, model, id, name, value, env)?;
        self.give_turns(model, &[name]);
        Ok(())
    }

    /// What a many2many gets from somebody who does not see all of it: what is hidden
    /// stays.
    fn with_hidden(
        &self,
        ctx: &Ctx,
        (model, id): (&str, i64),
        name: &str,
        value: Value,
        env: &Rc<Env>,
    ) -> R {
        let Value::Records(given) = &value else {
            return Ok(value);
        };
        if self.is_new(model, id) && self.slot(model, id, name).is_none() {
            return Ok(value);
        }
        let Value::Records(shown) = self.read(ctx, model, id, name, env)? else {
            return Ok(value);
        };
        let all = self.slot(model, id, name);
        let Some(Value::Records(all)) = all.filter(|all| !all.stale()).map(|all| all.value) else {
            return Ok(value);
        };
        let hidden = |id: &&i64| !shown.ids.contains(id) && !given.ids.contains(id);
        let hidden: Vec<i64> = all.ids.iter().filter(hidden).copied().collect();
        if hidden.is_empty() {
            return Ok(value);
        }
        let ids = given.ids.iter().copied().chain(hidden).collect();
        Ok(Value::records(&given.model, ids, Rc::clone(&given.env)))
    }

    /// The same as one part of a change: what is marked has no turn yet.
    fn assign_one(
        &self,
        ctx: &Ctx,
        model: &str,
        id: i64,
        name: &str,
        value: &Value,
        env: &Rc<Env>,
    ) -> R<()> {
        let field = self.known(model, name)?;
        // A value has no place in a row that was not loaded.
        self.must_be_there(model, id)?;
        if let Some(live) = self.live().filter(|_| field.company_dependent && id > 0) {
            return self.assign_of_company(ctx, live, model, id, field, value, env);
        }
        if let Some(live) = self
            .live()
            .filter(|_| field.stored && field.is_translated())
        {
            if live.has(model, id) {
                return self.assign_text(ctx, live, (model, id), field, value, env);
            }
        }
        let record = single(model, id, env);
        let adds = field.kind == "many2many" && matches!(value, Value::List(_));
        if adds && field.stored && id > 0 && self.slot(model, id, name).is_none() {
            let given = self.live().is_some_and(|live| live.has(model, id));
            if given {
                // What is added is added to what the database has.
                self.read(ctx, model, id, name, env)?;
            }
        }
        let mut value = self.convert(ctx, &record, name, value)?;
        if field.kind == "many2many" && field.stored && id > 0 && !env.su {
            value = self.with_hidden(ctx, (model, id), name, value, env)?;
        }
        // A new record is made after what it adds to, and with the same values.
        // One that is not stored has in a form what it was given too.
        let as_given = match field.is_inherited() {
            true => self.is_new(model, id),
            false => id < 0 && !field.writes_on(),
        };
        if !field.related.is_empty() && !as_given && !field.writes_on() {
            let now = self.read(ctx, model, id, name, env)?;
            if now.py_eq(&value) {
                return Ok(());
            }
            return Err(Exc::not_lowered(format!(
                "writing through the related field {model}.{name}"
            )));
        }
        let before = self.slot(model, id, name);
        // An amount that only needs rounding to be the new one is kept as it is,
        // unless it was forgotten: what is not stored Odoo does not keep until it is
        // computed again.
        if let (Some(slot), "monetary") = (&before, field.kind.as_str()) {
            if slot.value.truthy()
                && (field.stored || !slot.stale())
                && self
                    .convert_field(ctx, field, &record, &slot.value)?
                    .py_eq(&value)
            {
                self.put(model, id, name, slot.value.clone());
                return Ok(());
            }
        }
        let moved = |side: &Value| -> Vec<i64> {
            match side {
                Value::Records(r) if field.kind == "many2one" => r.ids.to_vec(),
                _ => Vec::new(),
            }
        };
        let owners: BTreeSet<i64> = before
            .iter()
            .flat_map(|s| moved(&s.value))
            .chain(moved(&value))
            .collect();
        let sides = (
            before.as_ref().map_or_else(Vec::new, |s| moved(&s.value)),
            moved(&value),
        );
        let mut slot = Slot::of(Some(field), value);
        // NULL is no zero: one that replaces the other is a change.
        let same = before.as_ref().is_some_and(|s| {
            s.present == slot.present
                && s.value.py_eq(&slot.value)
                && s.value.type_name() == slot.value.type_name()
        });
        // Odoo's cache keeps the value it has when it is given an equal one:
        // an object stays with its keys in the order they were in.
        if let (true, "json", Some(known)) = (same, field.kind.as_str(), &before) {
            if !known.stale() {
                slot.value = known.value.clone();
            }
        }
        let linked = |slot: Option<&Slot>| match slot.map(|s| &s.value) {
            Some(Value::Records(r)) if field.kind == "many2many" => r.ids.to_vec(),
            _ => Vec::new(),
        };
        let (had, has) = (linked(before.as_ref()), linked(Some(&slot)));
        self.put_slot(model, id, name, slot);
        let in_row = field.stored && !field.kind.ends_with("2many");
        if let Some(live) = self.live().filter(|_| in_row && before.is_some()) {
            if !same || Self::is_unknown(live, model, id, before.as_ref()) {
                live.changed(model, id);
            }
        }
        if !same {
            self.moves_between(ctx, (model, id), name, (&sides.0, &sides.1), env)?;
        }
        // The other side of a many2many that is in memory says the same, as
        // Odoo's cache of the inverse field does.
        let changed: Vec<i64> = had.iter().chain(&has).copied().collect();
        let changed = changed
            .into_iter()
            .filter(|other| had.contains(other) != has.contains(other));
        for other in changed.collect::<BTreeSet<i64>>() {
            for mirror in self.0.registry.mirrors(model, field) {
                let now = self.slot(&field.comodel, other, mirror);
                if let Some(Slot {
                    value: Value::Records(r),
                    ..
                }) = now.filter(|now| !now.stale())
                {
                    let mut ids: Vec<i64> = r.ids.iter().copied().filter(|i| *i != id).collect();
                    if has.contains(&other) {
                        ids.push(id);
                    }
                    let value = Value::records(model, ids, Rc::clone(&r.env));
                    self.in_step(&field.comodel, other, mirror, id, has.contains(&other));
                    self.put(&field.comodel, other, mirror, value);
                }
                // What depends on the other side is due, whether that side is
                // in memory or not.
                self.mark_for(model, id, &field.comodel, other, mirror);
            }
        }
        // What a method computes was marked with its dependents when that on
        // which it depends changed.
        let computed =
            self.0
                .computing
                .borrow()
                .contains(&(model.to_owned(), id, field.compute.clone()));
        // `write` marks also where the value is the same.
        if !computed && (!same || id > 0) {
            self.mark_after(model, id, name);
            for (owner, lines) in self.0.registry.backwards(model, name) {
                owners
                    .iter()
                    .for_each(|other| self.mark_for(model, id, owner, *other, lines));
            }
        }
        Ok(())
    }

    /// `with env.protecting(...)`: run `body` while nothing recomputes the
    /// fields these names give, nor those computed with them.
    pub fn protecting<T>(
        &self,
        model: &str,
        ids: &[i64],
        names: &[Rc<str>],
        body: impl FnOnce() -> R<T>,
    ) -> R<T> {
        let held: Vec<Place> = ids
            .iter()
            .flat_map(|id| self.protect(model, *id, names))
            .collect();
        let done = body();
        for place in held {
            self.0.protected.borrow_mut().remove(&place);
        }
        done
    }

    fn protect(&self, model: &str, id: i64, names: &[Rc<str>]) -> Vec<Place> {
        let mut held = Vec::new();
        let mut hold = |name: &str| {
            let place = (model.to_owned(), id, name.to_owned());
            if self.0.protected.borrow_mut().insert(place.clone()) {
                held.push(place);
            }
        };
        for name in names {
            let Some(field) = self.0.registry.field(model, name) else {
                continue;
            };
            if !field.compute.is_empty() {
                let all = self.0.registry.computed_by(model, &field.compute);
                all.for_each(|(other, _)| hold(other));
            } else if field.writes_on() || !field.related.is_empty() && field.precompute {
                // No other is computed with it.
                hold(name);
            }
        }
        held
    }

    /// `write` is called on records: who wrote them is written with them.
    fn wrote(&self, records: &Records) -> R<()> {
        if let Some(live) = self.live() {
            let user = records.env.user.unwrap_or(self.0.user);
            let model = &*records.model;
            // What depends on when it was written sees it before the row has it.
            let depend = self.0.registry.dependents(model, "write_date");
            let now = match depend.is_empty() {
                true => None,
                false => Some(Value::DateTime(self.now(None)?.into())),
            };
            for id in records.ids.iter() {
                live.wrote(&records.model, *id, user);
                if let Some(now) = &now {
                    self.must_be_there(model, *id)?;
                    let field = self.0.registry.field(model, "write_date");
                    self.load_slot(model, *id, "write_date", Slot::of(field, now.clone()));
                    self.mark_after(model, *id, "write_date");
                }
            }
        }
        Ok(())
    }

    /// `record.write(values)`: the values, then the inverse of each field that
    /// has one.
    pub fn write(&self, ctx: &Ctx, model: &str, id: i64, values: &Value, env: &Rc<Env>) -> R<()> {
        self.wrote(&Records {
            model: model.into(),
            ids: vec![id].into(),
            env: Rc::clone(env),
            place: ruff_python_polyfill::codebook::Place::default(),
        })?;
        let names = self.set(ctx, model, id, values, env)?;
        let names: Vec<&str> = names.iter().map(|n| &**n).collect();
        self.validate(ctx, model, id, &names, env)
    }

    /// Write what is one part of a change, without a check. The answer is what
    /// was written; [`Store::validate`] it when the change is complete.
    pub fn set(
        &self,
        ctx: &Ctx,
        model: &str,
        id: i64,
        values: &Value,
        env: &Rc<Env>,
    ) -> R<Vec<Rc<str>>> {
        let mut names = Vec::new();
        for name in iter(values)?.collect()? {
            names.push(text(&name)?);
        }
        self.protecting(model, &[id], &names, || {
            self.assign_all(ctx, model, id, values, env)?;
            names
                .iter()
                .try_for_each(|name| self.inverse(ctx, model, &[id], name, env))?;
            // A related field that can be written is written where it comes
            // from, as `write` on records does.
            let record = Records {
                model: model.into(),
                ids: vec![id].into(),
                env: Rc::clone(env),
                place: ruff_python_polyfill::codebook::Place::default(),
            };
            for name in &names {
                let field = self.known(model, name)?;
                let as_given = field.is_inherited() && self.is_new(model, id);
                if field.writes_on() && !as_given {
                    let key = Value::Str(Rc::clone(name));
                    let value = values.with_dict(|d| d.get(&key).cloned());
                    self.write_on(ctx, &record, field, &value.unwrap_or(Value::None))?;
                }
            }
            Ok(())
        })?;
        Ok(names)
    }

    /// The names that values are given for, in their own order, and the values
    /// in the order to convert them.
    fn in_order(&self, ctx: &Ctx, model: &str, values: &Value) -> R<(Vec<Rc<str>>, Named)> {
        let mut pairs = Vec::new();
        for item in iter(&ops::call_method(ctx, values, "items", Args::new())?)?.collect()? {
            let mut pair = ops::unpack(&item, 2)?;
            if let (Some(name), Some(value)) = (pair.next(), pair.next()) {
                pairs.push((text(&name)?, value));
            }
        }
        let given: Vec<Rc<str>> = pairs.iter().map(|(n, _)| Rc::clone(n)).collect();
        // An amount is rounded by its currency, which may depend on what kind
        // of line this is and on its move, so amounts come last.
        pairs.sort_by_key(|(name, _)| {
            self.0
                .registry
                .field(model, name)
                .map_or(4, |f| match f.kind.as_str() {
                    _ if !f.related.is_empty() => 3,
                    "many2one" => 0,
                    "monetary" => 2,
                    _ => 1,
                })
        });
        Ok((given, pairs))
    }

    /// Give a record values, and mark what depends on them. The names are in
    /// the order they were given in.
    fn assign_all(
        &self,
        ctx: &Ctx,
        model: &str,
        id: i64,
        values: &Value,
        env: &Rc<Env>,
    ) -> R<Vec<Rc<str>>> {
        let (given, pairs) = self.in_order(ctx, model, values)?;
        let names: Vec<Rc<str>> = pairs.iter().map(|(n, _)| Rc::clone(n)).collect();
        self.protecting(model, &[id], &names, || {
            for (name, value) in &pairs {
                self.assign_one(ctx, model, id, name, value, env)?;
            }
            // Written is changed, also when the value is the same, and so is the
            // list on the other side of a many2one.
            for name in &names {
                self.mark_after(model, id, name);
                let slot = self.slot(model, id, name);
                if let Some(Value::Records(r)) = slot.map(|s| s.value) {
                    for (owner, lines) in self.0.registry.backwards(model, name) {
                        let ids = r.ids.iter();
                        ids.for_each(|other| self.mark_for(model, id, owner, *other, lines));
                    }
                }
            }
            let changed: Vec<&str> = given.iter().map(|name| &**name).collect();
            self.give_turns(model, &changed);
            Ok(())
        })?;
        Ok(given)
    }

    /// Protect of each new record what it was given while `body` runs.
    pub fn protecting_each(
        &self,
        model: &str,
        made: &[(i64, Vec<Rc<str>>)],
        body: &dyn Fn() -> R<()>,
    ) -> R<()> {
        match made.split_first() {
            None => body(),
            Some(((id, names), rest)) => self.protecting(model, &[*id], names, || {
                self.protecting_each(model, rest, body)
            }),
        }
    }

    /// Run the inverse method of a field that records were given, if it has one.
    fn inverse(&self, ctx: &Ctx, model: &str, ids: &[i64], name: &str, env: &Rc<Env>) -> R<()> {
        let inverse = &self.known(model, name)?.inverse;
        if inverse.is_empty() {
            return Ok(());
        }
        let record = Records {
            model: model.into(),
            ids: ids.into(),
            env: Rc::clone(env),
            place: ruff_python_polyfill::codebook::Place::default(),
        };
        if let Some(answer) = self.answer(model, inverse) {
            answer(self, ctx, &record, Args::new())?;
        } else if let Some(method) = ctx.method(model, inverse) {
            (method.f)(ctx, Args::new().pos(Value::Records(Rc::new(record))))?;
        } else {
            return Err(Exc::not_lowered(format!(
                "{model}.{name} is written through {inverse}"
            )));
        }
        Ok(())
    }

    /// `model.create(values)`.
    pub fn create(&self, ctx: &Ctx, model: &str, values: &Value, env: &Rc<Env>) -> R<i64> {
        let id = self.begin(model);
        let names = self.set(ctx, model, id, values, env)?;
        self.validate_new(ctx, model, id, &names, env)?;
        Ok(id)
    }

    /// Check a new record: what it was given, what it has by default, and what
    /// is computed before it is stored.
    pub fn validate_new(
        &self,
        ctx: &Ctx,
        model: &str,
        id: i64,
        given: &[Rc<str>],
        env: &Rc<Env>,
    ) -> R<()> {
        let fields = self.0.registry.fields(model);
        let had = fields.filter(|(_, f)| f.precompute || f.default.is_some());
        let names: Vec<&str> = had
            .map(|(name, _)| name)
            .chain(given.iter().map(|n| &**n))
            .collect();
        self.validate(ctx, model, id, &names, env)
    }

    /// A new record that already has its values: what is not loaded into it is
    /// computed or empty.
    pub fn begin(&self, model: &str) -> i64 {
        let id = self.0.next_id.get();
        self.0.next_id.set(id + 1);
        self.begin_as(model, id);
        id
    }

    fn begin_as(&self, model: &str, id: i64) {
        self.0.rows.borrow_mut().table(model).insert(id, Row::new());
    }

    /// The values of a new record, with the defaults of what is not given.
    fn with_defaults(&self, ctx: &Ctx, model: &str, values: &Value, env: &Rc<Env>) -> R {
        if self.live().is_none() {
            return Ok(values.clone());
        }
        let is_given = |name: &str| values.with_dict(|d| d.get(&Value::str(name)).is_some());
        // What it adds to is there and has its values.
        let of_parent = |field: &Field| {
            field.is_inherited() && field.related.first().is_some_and(|by| is_given(by))
        };
        let fields = self.0.registry.fields(model);
        let fields = fields.filter(|(name, field)| !is_given(name) && !of_parent(field));
        let missing = fields.map(|(name, _)| Value::str(name));
        let missing = Args::new().pos(Value::list(missing.collect()));
        let none = Value::records(model, Vec::new(), Rc::clone(env));
        let mut all = Dict::default();
        ops::update(
            &mut all,
            &ops::call_method(ctx, &none, "default_get", missing)?,
        )?;
        ops::update(&mut all, values)?;
        Ok(Value::dict(all))
    }

    /// `model.default_get(names)`: what the context says, or the field.
    fn default_get(&self, ctx: &Ctx, records: &Records, names: &Value) -> R {
        let model = &*records.model;
        let mut out = Dict::default();
        // What somebody set goes before what the field says.
        let company = records.env.company.unwrap_or(self.0.company);
        let set = self
            .live()
            .map(|live| self.defaults_of(live, company, self.0.user));
        let set = set.transpose()?;
        let mut inherited: Vec<(&Field, Value)> = Vec::new();
        for name in iter(names)?.collect()? {
            let key = format!("default_{}", text(&name)?);
            if let Some(value) = records.env.context.get(&Value::str(key)) {
                out.insert(name, value.clone())?;
                continue;
            }
            let Some(field) = self.0.registry.field(model, &text(&name)?) else {
                continue;
            };
            // Of a field that each company has its own of, that is what it falls back to.
            let set = set.as_ref();
            let set = set.filter(|_| !field.company_dependent || field.default.is_none());
            let of_parent = field.is_inherited() && field.default.is_none();
            if let Some(value) = set.and_then(|all| all.get(&(model.into(), field.name.clone()))) {
                out.insert(name, decode_json(value))?;
                continue;
            }
            if let (true, Some(last)) = (of_parent, field.related.last()) {
                inherited.push((field, Value::str(&**last)));
                continue;
            }
            let value = match &field.default {
                None => continue,
                Some(Ok(value)) => constant(value)?,
                // Odoo computes it; so does whoever knows how.
                Some(Err(by)) if by == "odoo.orm.fields_temporal.Date.context_today" => {
                    let record = Value::Records(Rc::new(records.clone()));
                    let given = Args::new().pos(record);
                    builtins::call(ctx, "odoo.fields.Date.context_today", given)?
                }
                Some(Err(by)) => {
                    let known = format!("default {model}.{}", field.name);
                    // A function of a class that is compiled, as `Datetime.now`.
                    let compiled = by.rsplit_once('.').and_then(|(class, member)| {
                        let class = ruff_python_polyfill::class::named(ctx, class).ok()?;
                        let named = Args::new().pos(class).pos(Value::str(member));
                        builtins::call(ctx, "getattr", named).ok()
                    });
                    // `default=_get_default_color` is a method of the model itself.
                    // A `lambda` is one in harvest/registry/defaults.py.
                    let own = match by.rsplit_once('.') {
                        Some((class, name)) if class.starts_with("odoo.addons.") => name.to_owned(),
                        _ => format!("_default_of_{}", field.name),
                    };
                    let own = ctx.method(model, &own).map(|of| of.name);
                    match self.0.answers.get(known.as_str()) {
                        Some(answer) => answer(self, ctx, records, Args::new())?,
                        None if let Some(own) = own => {
                            let records = Value::Records(Rc::new(records.clone()));
                            ops::call_method(ctx, &records, own, Args::new())?
                        }
                        None if let Some(function) = compiled => {
                            ruff_python_polyfill::call::call(ctx, &function, Args::new())?
                        }
                        None if !field.stored => continue,
                        None => return Err(Exc::not_lowered(known)),
                    }
                }
            };
            out.insert(name, value)?;
        }
        for by in self.0.registry.delegates(model) {
            let of = inherited
                .iter()
                .filter(|(f, _)| f.related.first() == Some(&by.name));
            let names: Vec<Value> = of.map(|(_, name)| name.clone()).collect();
            if !names.is_empty() {
                let parent = Value::records(&by.comodel, Vec::new(), Rc::clone(&records.env));
                let names = Args::new().pos(Value::list(names));
                let of_parent = ops::call_method(ctx, &parent, "default_get", names)?;
                ops::update(&mut out, &of_parent)?;
            }
        }
        Ok(Value::dict(out))
    }

    fn unlink(&self, model: &str, id: i64) {
        let mut led = Vec::new();
        let mut rows = self.0.rows.borrow_mut();
        let row = rows.get_mut(model).and_then(|rows| rows.get_mut(id));
        if let Some(mut row) = row {
            for (name, slot) in row.as_ref().iter() {
                if let Value::Records(r) = &slot.value {
                    led.push((name.to_owned(), Rc::clone(r)));
                }
            }
            row.clear();
        }
        drop(rows);
        for (name, r) in led {
            for (owner, lines) in self.0.registry.backwards(model, &name) {
                r.ids.iter().for_each(|id| self.changed(owner, *id, lines));
            }
        }
    }

    /// Compute what is due: every stored field whose value is stale or, on a new
    /// record, not there yet, as Odoo does before it asks the database. A field
    /// whose method is not compiled stays due.
    fn flush(&self, ctx: &Ctx, only: Option<&str>, env: &Rc<Env>) -> R<()> {
        self.compute_due(ctx, only, None, None, env)
    }

    /// The same for some records and some fields of a model.
    fn compute_due(
        &self,
        ctx: &Ctx,
        only: Option<&str>,
        ids: Option<&[i64]>,
        names: Option<&[Rc<str>]>,
        env: &Rc<Env>,
    ) -> R<()> {
        // What one method assigns can make due what another computed before, and
        // what it changes may be searched for only once it is done.
        loop {
            if let Some(live) = self.live() {
                self.settle_later(ctx, live, false)?;
            }
            let mut due = self.due(ctx, only);
            due.retain(|(_, id, name)| {
                ids.is_none_or(|ids| ids.contains(id))
                    && names.is_none_or(|names| names.iter().any(|n| **n == **name))
            });
            if due.is_empty() {
                return Ok(());
            }
            for (model, id, name) in due {
                // What was computed with another meanwhile is not asked for: nobody reads it.
                match self.is_due(&model, id, &name) {
                    true => self.read(ctx, &model, id, &name, env)?,
                    false => self.read(ctx, &model, id, &name, &sudo(env))?,
                };
            }
        }
    }

    /// `records.flush_recordset(names)`, or `model.flush_model(names)` without
    /// ids: compute these fields, and write the model when one of them waits.
    fn flush_on(
        &self,
        ctx: &Ctx,
        model: &str,
        ids: Option<&[i64]>,
        names: Option<&[Rc<str>]>,
        env: &Rc<Env>,
    ) -> R<()> {
        self.compute_due(ctx, Some(model), ids, names, env)?;
        let Some(live) = self.live() else {
            return Ok(());
        };
        match names {
            Some(names) if !self.is_unwritten(live, model, names)? => Ok(()),
            _ => self.write_rows(ctx, Some(model)),
        }
    }

    fn flush_fields(&self, ctx: &Ctx, model: &str, names: &[Rc<str>], env: &Rc<Env>) -> R<()> {
        self.flush_on(ctx, model, None, Some(names), env)
    }

    /// `cr.precommit`, an `odoo.tools.misc.Callbacks`.
    fn precommit(&self, ctx: &Ctx) -> R {
        if let Some(known) = self.0.precommit.get() {
            return Ok(known.clone());
        }
        let class = ruff_python_polyfill::class::named(ctx, "odoo.tools.misc.Callbacks")?;
        let new = ruff_python_polyfill::call::call(ctx, &class, Args::new())?;
        Ok(self.0.precommit.get_or_init(|| new).clone())
    }

    /// `cr.flush()`: all is written, and what was to be done before the
    /// changes are kept is done, which may leave more of either.
    pub fn commit(&self, ctx: &Ctx, env: &Rc<Env>) -> R<()> {
        self.flush_cursor(ctx, env)?;
        self.signal()
    }

    fn flush_cursor(&self, ctx: &Ctx, env: &Rc<Env>) -> R<()> {
        for _ in 0..10 {
            self.flush_all(ctx, env)?;
            let Some(waiting) = self.0.precommit.get() else {
                break;
            };
            let left = builtins::call(ctx, "len", Args::new().pos(waiting.clone()))?;
            if matches!(left, Value::Int(0)) {
                break;
            }
            ops::call_method(ctx, waiting, "run", Args::new())?;
        }
        Ok(())
    }

    /// `env.flush_all()`. What is computed is so in that environment.
    pub fn flush_all(&self, ctx: &Ctx, env: &Rc<Env>) -> R<()> {
        self.flush(ctx, None, env)?;
        self.refuse_unknown(ctx, env)?;
        self.write_rows(ctx, None)
    }

    fn due(&self, ctx: &Ctx, only: Option<&str>) -> Vec<Place> {
        self.waiting(only, |model, field| {
            match (field.related.is_empty(), field.compute.is_empty()) {
                (false, _) => self.live().is_some(),
                (true, empty) => !empty && self.can_compute(ctx, model, &field.compute),
            }
        })
    }

    /// Whether a value came to be due after the change whose search runs now.
    fn is_marked_later(&self, slot: &Slot) -> bool {
        let frontier = self.0.frontier.get();
        slot.stale() && frontier.is_some_and(|frontier| slot.marked > frontier)
    }

    /// The stored fields of this kind whose value is stale or, on a new record,
    /// not there yet.
    fn waiting(&self, only: Option<&str>, kind: impl Fn(&str, &Field) -> bool) -> Vec<Place> {
        let mut due = Vec::new();
        // What is held or being computed now is due after that: to read it here would
        // not change it.
        let held = |set: &Holding, model: &str, id: i64, what: &str| {
            set.borrow()
                .contains(&(model.to_owned(), id, what.to_owned()))
        };
        let waits = |model: &str, id: i64, field: &Field, known: Option<&Slot>| {
            !known.is_some_and(|slot| self.is_marked_later(slot))
                && field.stored
                && !(known.is_some() && held(&self.0.protected, model, id, &field.name))
                && !held(&self.0.computing, model, id, &field.compute)
                && kind(model, field)
        };
        let rows = self.0.rows.borrow();
        let of = rows
            .iter()
            .filter(|(model, _)| only.is_none_or(|only| only == *model));
        for (model, rows) in of {
            for (name, id, row, slot) in rows.values() {
                if id > 0 && row.present && slot.stale() {
                    let field = self.0.registry.field(model, name);
                    if field.is_some_and(|field| waits(model, id, field, Some(slot))) {
                        due.push((model.to_owned(), id, name.to_owned()));
                    }
                }
            }
            // Of a new record also what nothing is known of.
            for (id, row) in rows.range(1..) {
                if row.present && row.created {
                    for (name, field) in self.0.registry.fields(model) {
                        if row.slot(name).is_none() && waits(model, id, field, None) {
                            due.push((model.to_owned(), id, name.to_owned()));
                        }
                    }
                }
            }
        }
        drop(rows);
        // As Odoo goes through them: one field after the other, of all records. Those
        // of a model are taken as they are declared, and all as they came to be due.
        let turns = self.0.due.borrow();
        due.sort_by_cached_key(|(model, id, name)| {
            let turn = || turns.get(&(model.clone(), name.clone()));
            let turn = only.map_or_else(|| turn().map_or(usize::MAX, |(turn, _)| *turn), |_| 0);
            let field = self.0.registry.field(model, name);
            // The records of a field as they came to be due, which is the
            // order that Odoo computes them in.
            let known = turns.get(&(model.clone(), name.clone()));
            let at = known.and_then(|(_, ids)| ids.iter().position(|other| other == id));
            (
                turn,
                model.clone(),
                field.map(|f| f.place),
                at.unwrap_or(usize::MAX),
                *id,
            )
        });
        due
    }

    /// Where a record stands among those that a field is due on.
    fn due_at(&self, model: &str, name: &str, id: i64) -> usize {
        let due = self.0.due.borrow();
        let known = due.get(&(model.to_owned(), name.to_owned()));
        let at = known.and_then(|(_, ids)| ids.iter().position(|other| *other == id));
        at.unwrap_or(usize::MAX)
    }

    /// What the next transaction finds: everything computed, and the records of each
    /// many2many of the model's records in the order of their own model, not in the order they
    /// were given.
    pub fn settle(&self, ctx: &Ctx, model: &str) -> R<()> {
        self.flush(ctx, None, &self.env())?;
        self.read_again(ctx, model)
    }

    /// Forget what is only in memory.
    fn read_again(&self, ctx: &Ctx, model: &str) -> R<()> {
        // What has no column is computed again when it is needed again.
        self.0.rows.borrow_mut().each(|model, rows| {
            rows.each_column(|name, slots| {
                let field = self.0.registry.field(model, name);
                if field.is_some_and(|f| !f.stored && !f.compute.is_empty()) {
                    slots.filter(|slot| !slot.loaded).for_each(Slot::clear);
                }
            });
        });
        self.reload();
        let relations: Vec<&Field> = self
            .0
            .registry
            .fields(model)
            .map(|(_, f)| f)
            .filter(|f| f.kind == "many2many")
            .collect();
        for id in self.ids(model) {
            for field in &relations {
                let Some(Slot {
                    value: Value::Records(r),
                    state: State::Current,
                    ..
                }) = self.slot(model, id, &field.name)
                else {
                    continue;
                };
                if r.ids.len() > 1 {
                    let ids = self.ordered(ctx, &field.comodel, &r, false)?;
                    self.put(
                        model,
                        id,
                        &field.name,
                        Value::records(&field.comodel, ids, Rc::clone(&r.env)),
                    );
                }
            }
        }
        Ok(())
    }

    /// What a column gives back is not always what it was given: `numeric` has
    /// no negative zero, and `jsonb` orders its keys, shorter ones first.
    fn reload(&self) {
        self.0.rows.borrow_mut().each(|model, rows| {
            rows.each_column(|name, slots| {
                let Some(field) = self.0.registry.field(model, name).filter(|f| f.stored) else {
                    return;
                };
                for slot in slots {
                    let read = match (field.kind.as_str(), &slot.value) {
                        ("monetary", Value::Float(x)) => Value::Float(unsigned_zero(*x)),
                        ("float", Value::Float(x)) if field.digits.is_some() => {
                            Value::Float(unsigned_zero(*x))
                        }
                        ("json", Value::Dict(d)) => jsonb(&d.borrow()),
                        ("json", Value::FrozenDict(d)) => jsonb(d),
                        _ => continue,
                    };
                    slot.value = read;
                }
            });
        });
    }

    /// What a model is ordered by, which a method of it can say by the context.
    fn order(&self, ctx: &Ctx, model: &str, env: &Rc<Env>) -> R<Cow<'_, [(String, bool)]>> {
        let registry = &self.0.registry;
        let order = registry.order(model);
        let order = order.ok_or_else(|| Exc::not_lowered(format!("the order of {model}")))?;
        if registry.attribute(model, "_order").is_some() {
            return Ok(Cow::Borrowed(order));
        }
        let none = Value::records(model, Vec::new(), Rc::clone(env));
        let order = ops::attr(ctx, &none, "_order")?;
        Ok(Cow::Owned(ordered_by(&text(&order)?)))
    }

    /// Records in the order of their model. What of it is due is computed, but
    /// not for those that were `in_order` before.
    fn ordered(&self, ctx: &Ctx, model: &str, records: &Records, in_order: bool) -> R<Vec<i64>> {
        let ranked = self.ordered_through(ctx, model, records, in_order, &[])?;
        Ok(ranked.into_iter().map(|(id, _)| id).collect())
    }

    /// The same for records to which these many2one fields led. Each has its rank, which
    /// several have that the order does not tell apart.
    fn ordered_through(
        &self,
        ctx: &Ctx,
        model: &str,
        records: &Records,
        in_order: bool,
        seen: &[&Field],
    ) -> R<Vec<(i64, i64)>> {
        let order = self.order(ctx, model, &records.env)?;
        let mut keyed = Vec::with_capacity(records.ids.len());
        for id in records.ids.iter() {
            let mut key = Vec::with_capacity(order.len());
            for (field, _) in order.iter() {
                let value = match field.as_str() {
                    "id" => Value::Int(*id),
                    field => match self.slot(model, *id, field) {
                        Some(slot) if in_order && slot.stale() => slot.value,
                        _ => self.read(ctx, model, *id, field, &records.env)?,
                    },
                };
                let null = self.is_null(model, *id, field) == Some(true);
                key.push((!null).then_some(value));
            }
            keyed.push((key, *id));
        }
        // By a many2one records are in the order of those that it leads to.
        for (at, (name, _)) in order.iter().enumerate() {
            let field = self.0.registry.field(model, name);
            let Some(field) = field.filter(|field| field.kind == "many2one") else {
                continue;
            };
            let mut others = Vec::new();
            for (key, _) in &keyed {
                if let Some(Value::Records(to)) = &key[at] {
                    others.extend(to.ids.first().filter(|id| !others.contains(*id)));
                }
            }
            let mut ranks = Vec::new();
            if others.len() > 1 && !seen.iter().any(|known| std::ptr::eq(*known, field)) {
                let to = Value::records(&field.comodel, others, Rc::clone(&records.env));
                let Value::Records(to) = to else { continue };
                let seen: Vec<_> = seen.iter().copied().chain([field]).collect();
                ranks = self.ordered_through(ctx, &field.comodel, &to, in_order, &seen)?;
            }
            for (key, _) in &mut keyed {
                let place = match &key[at] {
                    Some(Value::Records(to)) => to.ids.first().map(|id| {
                        let rank = ranks.iter().find(|(other, _)| other == id);
                        Value::Int(rank.map_or(0, |(_, rank)| *rank))
                    }),
                    _ => None,
                };
                key[at] = place;
            }
        }
        let failed = Cell::new(None);
        let compared = |a: &[Option<Value>], b: &[Option<Value>]| {
            for ((p, q), (_, descending)) in a.iter().zip(b).zip(order.iter()) {
                // PostgreSQL takes NULL for greater than any value.
                let found = match (p, q) {
                    (Some(p), Some(q)) => ops::compare(p, q),
                    (p, q) => Ok(Some(p.is_none().cmp(&q.is_none()))),
                };
                match found {
                    Ok(Some(Ordering::Equal)) => {}
                    Ok(Some(found)) => return if *descending { found.reverse() } else { found },
                    Ok(None) => {}
                    Err(e) => failed.set(Some(failed.take().unwrap_or(e))),
                }
            }
            Ordering::Equal
        };
        keyed.sort_by(|(a, x), (b, y)| compared(a, b).then(x.cmp(y)));
        let (mut ranked, mut rank) = (Vec::with_capacity(keyed.len()), 0);
        for (at, (key, id)) in keyed.iter().enumerate() {
            if at > 0 && compared(&keyed[at - 1].0, key) != Ordering::Equal {
                rank += 1;
            }
            ranked.push((*id, rank));
        }
        failed.take().map_or(Ok(ranked), Err)
    }

    /// What to give a [`Ctx`] as its host.
    pub fn host(&self) -> Rc<dyn Host> {
        Rc::new(self.clone())
    }
}

fn unsigned_zero(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x
    }
}

/// A flat object as `jsonb` returns it.
fn jsonb(dict: &Dict) -> Value {
    let mut map = dict.map.clone();
    map.sort_by(|a, _, b, _| match (&a.0, &b.0) {
        (Value::Str(a), Value::Str(b)) => (a.len(), a.as_bytes()).cmp(&(b.len(), b.as_bytes())),
        _ => Ordering::Equal,
    });
    for value in map.values_mut() {
        if let Value::Float(x) = value {
            *x = unsigned_zero(*x);
        }
    }
    Value::dict(Dict { map, factory: None })
}

/// The parts of an x2many command, the first of which is its number: Odoo's
/// `Command` is an enumeration of them.
fn parts(command: &Value) -> R<Vec<Value>> {
    let mut parts = iter(command)?.collect()?;
    if let Some(Value::Instance(command)) = parts.first() {
        if let Some(number) = command.number {
            parts[0] = Value::Int(number);
        }
    }
    Ok(parts)
}

/// Odoo's `SQL`, as its own class has it.
struct Sql {
    code: Rc<str>,
    params: Value,
}

impl Sql {
    fn of(ctx: &Ctx, sql: &Value) -> R<Self> {
        match (
            ruff_python_polyfill::ops::attr(ctx, sql, "code")?,
            ruff_python_polyfill::ops::attr(ctx, sql, "params")?,
        ) {
            (Value::Str(code), params) => Ok(Self { code, params }),
            _ => Err(Exc::type_error("a query is SQL")),
        }
    }
}

/// One x2many command on a list of ids; `there` gives the ids that those of the
/// command have in it.
fn apply(ids: &mut Vec<i64>, command: &Value, there: &dyn Fn(Vec<i64>) -> Vec<i64>) -> R<()> {
    let parts = parts(command)?;
    let refused = || Exc::not_lowered(format!("the relation command {command:?}"));
    match &*parts {
        [Value::Int(3), Value::Int(id), ..] => {
            let gone = there(vec![*id]);
            ids.retain(|id| !gone.contains(id));
        }
        [Value::Int(4), Value::Int(id), ..] => ids.extend(there(vec![*id])),
        [Value::Int(5), ..] => ids.clear(),
        [Value::Int(6), _, new] => {
            let mut set = Vec::new();
            for id in iter(new)?.collect()? {
                match id {
                    Value::Int(id) => set.push(id),
                    _ => return Err(refused()),
                }
            }
            *ids = there(set);
        }
        _ => return Err(refused()),
    }
    once(ids);
    Ok(())
}

/// The model `env.cr` stands for.
const CURSOR: &str = "odoo.sql_db.Cursor";
/// `env.cache`, likewise.
const CACHE: &str = "odoo.orm.Cache";
/// A savepoint of the transaction, likewise.
const SAVEPOINT: &str = "odoo.sql_db.Savepoint";
/// Its id: whether what the store knows goes with it.
const PLAIN: i64 = 1;
const FLUSHING: i64 = 2;
/// What a model makes of the values of new records.
const PREPARE: &str = "_prepare_create_values";
/// `env.registry`, likewise.
const POOL: &str = "odoo.orm.Registry";

/// A method that computes a field, and the texts that it is given besides the
/// records, where the field says `lambda self: self.method("a", "b")`. The
/// registry has it as `method(a,b)`.
fn with_arguments(method: &str) -> (&str, impl Iterator<Item = &str>) {
    let (name, given) = method.split_once('(').unwrap_or((method, ""));
    let given = given.strip_suffix(')').unwrap_or(given);
    (name, given.split(',').filter(|text| !text.is_empty()))
}

impl Host for Store {
    fn field_type(&self, model: &str, name: &str) -> Option<FieldType> {
        const OWN: [(&str, &str); 13] = [
            (POOL, "_field_trigger_trees"),
            (CURSOR, "cache"),
            (CURSOR, "dbname"),
            (CURSOR, "IN_MAX"),
            (CURSOR, "precommit"),
            (POOL, "_init_modules"),
            (POOL, "field_computed"),
            (POOL, "field_depends"),
            (POOL, "_field_triggers"),
            (POOL, "field_inverses"),
            (POOL, "not_null_fields"),
            (POOL, "ready"),
            (POOL, "has_trigram"),
        ];
        // `registry[model]`: the class of a model.
        if OWN.contains(&(model, name)) || (model == POOL && self.0.registry.names_a_class(name)) {
            return Some(FieldType::Scalar);
        }
        self.0.registry.field(model, name).map(Field::field_type)
    }

    fn model_attr(&self, model: &str, name: &str) -> Option<Value> {
        if name == "_onchange_methods" {
            return self.onchange_methods(model).ok();
        }
        // `registry[model]._fields`, as `One2many` asks for its inverse.
        if name == "_fields" {
            return Some(Value::Fields(model.into(), self.field_names(model)));
        }
        // The class says it, and a field that leads to such a record knows it.
        if name == "_inherits" && self.0.registry.attribute(model, "_derives").is_some() {
            let mut all = Dict::default();
            for (by, field) in self.0.registry.fields(model) {
                if field.is_delegate() {
                    let to = Value::str(field.comodel.as_str());
                    all.insert(to, Value::str(by)).ok()?;
                }
            }
            return Some(Value::dict(all));
        }
        Some(match self.0.registry.attribute(model, name)? {
            "" => Value::None,
            text => Value::str(text),
        })
    }

    fn field(&self, ctx: &Ctx, record: &Records, name: &str) -> R {
        if (&*record.model, name) == (CURSOR, "cache") {
            let new = || Value::dict(Dict::default());
            return Ok(self.0.cache.get_or_init(new).clone());
        }
        if (&*record.model, name) == (CURSOR, "dbname") {
            let rows = self.ask("SELECT current_database()::text", &Value::None)?;
            let name = rows.into_iter().flatten().next();
            return name.ok_or_else(|| Exc::not_lowered("the name of the database"));
        }
        if (&*record.model, name) == (CURSOR, "IN_MAX") {
            return Ok(Value::Int(1000));
        }
        if (&*record.model, name) == (CURSOR, "precommit") {
            return self.precommit(ctx);
        }
        if &*record.model == POOL && self.0.registry.names_a_class(name) {
            return Ok(Value::Model(name.into()));
        }
        if &*record.model == POOL {
            return match name {
                "field_computed" => self.field_computed(),
                "field_depends" => self.field_depends(),
                "_field_trigger_trees" => {
                    let new = || Value::dict(Dict::default());
                    Ok(self.0.trigger_trees.get_or_init(new).clone())
                }
                "not_null_fields" => self.not_null_fields(ctx),
                "_field_triggers" => self.field_triggers(),
                // No addon is being installed.
                "ready" => Ok(Value::Bool(true)),
                // With it a search of a text in several languages gets one more condition, for
                // an index that makes it faster. What it finds is the same.
                "has_trigram" => Ok(Value::Bool(false)),
                // The modules that are loaded: those that are installed.
                "_init_modules" => {
                    let sql =
                        "SELECT name FROM ir_module_module WHERE state = 'installed' ORDER BY name";
                    let names = self.ask(sql, &Value::None)?;
                    let names = Value::list(names.into_iter().flatten().collect());
                    builtins::call(ctx, "set", Args::new().pos(names))
                }
                _ => self.field_inverses(),
            };
        }
        let id = record.ids.first().copied().unwrap_or(0);
        Ok(
            match self.read(ctx, &record.model, id, name, &record.env)? {
                // A relation is read in the environment of its record.
                Value::Records(r) => {
                    let ids = self.active(ctx, &record.model, name, &r, &record.env)?;
                    Value::records(&r.model, ids, Rc::clone(&record.env))
                }
                value => value,
            },
        )
    }

    fn set_field(&self, ctx: &Ctx, record: &Records, name: &str, value: Value) -> R<()> {
        let model = &*record.model;
        // Outside of what computes it, an assignment is a `write`, which may be
        // more than that of the ORM.
        let writes = self.can_compute(ctx, model, "write");
        let mut others = Vec::new();
        for id in record.ids.iter() {
            if !writes || *id <= 0 || self.is_held(model, *id, name) {
                // Without a method of its own it is the `write` of the ORM.
                if !self.is_held(model, *id, name) {
                    let one = Records {
                        ids: vec![*id].into(),
                        ..record.clone()
                    };
                    // As `write` would: who may not write it does not.
                    if *id > 0 && !record.env.su {
                        let write = Args::new().pos(Value::str("write"));
                        let one = Value::Records(Rc::new(one.clone()));
                        ops::call_method(ctx, &one, "check_access", write)?;
                    }
                    self.wrote(&one)?;
                }
                self.assign(ctx, model, *id, name, &value, &record.env)?;
            } else {
                others.push(*id);
            }
        }
        if others.is_empty() {
            return Ok(());
        }
        let mut values = Dict::default();
        values.insert(Value::str(name), to_write(self.known(model, name)?, &value))?;
        let others = Value::records(model, others, Rc::clone(&record.env));
        let values = Args::new().pos(Value::dict(values));
        ops::call_method(ctx, &others, "write", values).map(|_| ())
    }

    fn new_id(&self, ctx: &Ctx, model: &str, id: i64) -> R<Option<Value>> {
        let of = (model.to_owned(), id);
        if let Some(known) = self.0.new_ids.borrow().get(&of) {
            return Ok(Some(known.clone()));
        }
        let class = ruff_python_polyfill::class::named(ctx, NEW_ID)?;
        let origin = self.origin(model, id).map_or(Value::None, Value::Int);
        let reference = {
            let rows = self.0.rows.borrow();
            let row = rows.get(model).and_then(|rows| rows.get(id));
            row.and_then(|row| row.reference.clone())
        };
        let of_what = Args::new()
            .pos(origin)
            .pos(reference.unwrap_or(Value::None));
        let new = ruff_python_polyfill::call::call(ctx, &class, of_what)?;
        if let Value::Instance(new) = &new {
            let mut attrs = new.attrs.borrow_mut();
            attrs.insert(NUMBER.into(), Value::Int(id));
        }
        self.0.new_ids.borrow_mut().insert(of, new.clone());
        Ok(Some(new))
    }

    fn number_of(&self, model: &str, id: &Value) -> Option<i64> {
        if let Some(known) = number_of(id) {
            return Some(known);
        }
        // `NewId(5)`: the one that stands for the record 5.
        let Value::Instance(new) = id else {
            return None;
        };
        let origin = new.attrs.borrow().get("origin").cloned();
        let (Some(Value::Int(origin)), NEW_ID) = (origin, new.class.name) else {
            return None;
        };
        let number = self.stand_in(model, origin);
        let mut attrs = new.attrs.borrow_mut();
        attrs.insert(NUMBER.into(), Value::Int(number));
        Some(number)
    }

    fn origin(&self, model: &str, id: i64) -> Option<i64> {
        if id >= 0 {
            return Some(id);
        }
        let rows = self.0.rows.borrow();
        rows.get(model)?.get(id)?.origin
    }

    fn placeholder(&self, ctx: &Ctx, records: &Records) -> R<i64> {
        // A record that is not stored and was given nothing.
        let nothing = Value::dict(Dict::default());
        self.unstored(ctx, &records.model, &nothing, &records.env, &mut Vec::new())
    }

    fn model_derives(&self, model: &str, of: &str) -> R<bool> {
        let known = self.0.registry.derives(model, of);
        known.ok_or_else(|| Exc::not_lowered(format!("whether {model} derives from {of}")))
    }

    fn field_names(&self, model: &str) -> Option<Rc<[Rc<str>]>> {
        if let Some(known) = self.0.field_names.borrow().get(model) {
            return Some(Rc::clone(known));
        }
        // `_fields` has them in the order that they are declared in.
        let known = self.0.registry.fields(model);
        let mut known: Vec<_> = known.map(|(name, f)| (f.place, name)).collect();
        known.sort_unstable();
        let names = known.into_iter().map(|(_, name)| name);
        let names: Vec<Rc<str>> = names.filter(|n| *n != "id").map(Rc::from).collect();
        if names.is_empty() {
            return None;
        }
        let names: Rc<[Rc<str>]> = std::iter::once(Rc::from("id")).chain(names).collect();
        let mut all = self.0.field_names.borrow_mut();
        all.insert(model.to_owned(), Rc::clone(&names));
        Some(names)
    }

    fn field_class(&self, model: &str, name: &str) -> Option<&str> {
        if name == "id" {
            return Some("odoo.orm.fields_misc.Id");
        }
        let field = self.0.registry.field(model, name)?;
        (!field.class.is_empty()).then_some(&*field.class)
    }

    fn field_own(&self, ctx: &Ctx, model: &str, name: &str, attr: &str) -> R<Option<Value>> {
        let unknown = || Exc::not_lowered(format!("{model}.{name}'s field.{attr}"));
        match attr {
            "name" => return Ok(Some(Value::str(name))),
            "model_name" => return Ok(Some(Value::str(model))),
            "related_field" | "inherited_field" if name != "id" => {
                return self
                    .field_behind(model, name, attr == "inherited_field")
                    .map(Some);
            }
            // The database has every field as it is declared, and its caption in English.
            "string" if self.live().is_some() => {
                let sql = "SELECT field_description ->> 'en_US' FROM ir_model_fields WHERE model = %s AND name = %s";
                let given = Value::list(vec![Value::str(model), Value::str(name)]);
                let said = self.ask(sql, &given)?;
                let said = said.first().and_then(|row| row.first()).cloned();
                return said.ok_or_else(unknown).map(Some);
            }
            _ if NOT_KNOWN.contains(&attr) => return Err(unknown()),
            _ if name == "id" => return Ok(None),
            _ => {}
        }
        let field = self.known(model, name)?;
        let named = |text: &str| match text {
            "" => Ok(Value::None),
            "?" => Err(unknown()),
            text => Ok(Value::str(text)),
        };
        Ok(Some(match attr {
            "store" => Value::Bool(field.stored),
            "readonly" => Value::Bool(field.readonly),
            "copy" => Value::Bool(field.copied),
            "precompute" => Value::Bool(field.precompute),
            "company_dependent" => Value::Bool(field.company_dependent),
            "comodel_name" if field.is_relation() => Value::str(field.comodel.as_str()),
            "inverse_name" if field.kind == "one2many" => Value::str(field.inverse_name.as_str()),
            "currency_field" if field.kind == "monetary" => named(&field.currency_field)?,
            "ondelete" if field.kind == "many2one" => named(&field.ondelete)?,
            "relation" | "column1" | "column2" if field.kind == "many2many" => {
                match (&field.relation, attr) {
                    (Some((table, _, _)), "relation") => Value::str(table.as_str()),
                    (Some((_, one, _)), "column1") => Value::str(one.as_str()),
                    (Some((_, _, other)), _) => Value::str(other.as_str()),
                    (None, _) => Value::None,
                }
            }
            "translate" if field.kind == "html" && field.lacks(attr) => {
                func("html_translate", |_, _| {
                    Err(Exc::not_lowered("odoo.tools.translate.html_translate"))
                })
            }
            "related" if field.related.is_empty() => Value::None,
            "related" => Value::str(field.related.join(".")),
            // The store follows the path itself.
            "compute" if !field.related.is_empty() => func("_compute_related", |_, _| {
                Err(Exc::not_lowered("field._compute_related()"))
            }),
            "compute" => named(&field.compute)?,
            "inverse" => named(&field.inverse)?,
            "search" if !field.related.is_empty() && !field.search.is_empty() => {
                // A method of its class.
                let this = Value::Field(Rc::new((model.into(), name.into())));
                ops::attr(ctx, &this, "_search_related")?
            }
            "search" => named(&field.search)?,
            _ => {
                if let Some(value) = field.own.get(attr) {
                    return plain(value).map(Some);
                }
                let others = field.own.get("?").and_then(|others| others.as_array());
                return match others.is_some_and(|o| o.iter().any(|o| o == attr)) {
                    true => Err(unknown()),
                    false => Ok(None),
                };
            }
        }))
    }

    fn field_attr(&self, model: &str, name: &str, attr: &str) -> R {
        self.known(model, name)?;
        match attr {
            // The value of a record, or of all of them for a relation.
            "__get__" => {
                let name = Value::str(name);
                Ok(func(attr, move |ctx, args| match &*args.pos {
                    [records @ Value::Records(_)] => ops::getitem(ctx, records, &name),
                    _ => Err(Exc::type_error("__get__() takes records")),
                }))
            }
            _ => Err(Exc::not_lowered(format!("{model}.{name}'s field.{attr}"))),
        }
    }

    fn field_call(&self, ctx: &Ctx, model: &str, name: &str, method: &str, args: Args) -> R {
        if name != "id" {
            self.known(model, name)?;
        }
        let named = |name| args.kw.iter().find(|(n, _)| &**n == name).map(|(_, v)| v);
        match (method, &*args.pos) {
            // What it keeps of records is what the database says of them when
            // it is asked, and a value that is here already stays.
            ("_insert_cache", [Value::Records(_), _]) => Ok(Value::None),
            ("_update_cache", [Value::Records(records), value, ..]) => {
                self.update_cache(ctx, records, self.known(model, name)?, value)?;
                Ok(Value::None)
            }
            // The other side of a relation is read from this one.
            ("_update_inverse", [Value::Records(_), Value::Records(_)]) => Ok(Value::None),
            ("_convert", [Value::None | Value::Bool(false), ..]) => Ok(Value::None),
            // What the record has was made safe when it was given.
            ("_convert", [value, ..])
                if args
                    .pos
                    .get(2)
                    .or(named("validate"))
                    .is_some_and(|v| !v.truthy()) =>
            {
                Ok(value.clone())
            }
            // Only of an empty text is it known what is left of it, and of one
            // that is clean.
            ("_convert", [value @ (Value::Str(text) | Value::Markup(text)), ..])
                if text.is_empty() =>
            {
                Ok(value.clone())
            }
            ("_convert", [value @ (Value::Str(text) | Value::Markup(text)), ..])
                if let Some(kept) = self.0.clean.and_then(|clean| clean(model, name, text)) =>
            {
                // What was clean stays the value that it was.
                Ok(match kept == **text {
                    true => value.clone(),
                    false => Value::Markup(kept.into()),
                })
            }
            ("_description_string", [env]) if self.live().is_some() => {
                let sql = "SELECT name, COALESCE(NULLIF(field_description ->> %s, ''), field_description ->> 'en_US')
                    FROM ir_model_fields WHERE model = %s";
                let label = self.said_of_fields(sql, env, model)?;
                let label = label
                    .get(name)
                    .and_then(|rows| rows.first()?.first().cloned());
                label.ok_or_else(|| Exc::new("KeyError", format!("'{name}'")))
            }
            ("_description_selection", [env]) if self.live().is_some() => {
                let sql = "SELECT f.name, s.value, COALESCE(NULLIF(s.name ->> %s, ''), s.name ->> 'en_US')
                    FROM ir_model_fields_selection s JOIN ir_model_fields f ON f.id = s.field_id
                    WHERE f.model = %s ORDER BY s.sequence, s.id";
                let all = self.said_of_fields(sql, env, model)?;
                let field = self.known(model, name)?;
                if !all.contains_key(name) && field.lacks("selection") {
                    return self.selection_of(ctx, model, field, env);
                }
                let all = all.get(name).into_iter().flatten().cloned();
                Ok(Value::list(all.map(Value::tuple).collect()))
            }
            _ => Err(Exc::not_lowered(format!(
                "{model}.{name}'s field.{method}()"
            ))),
        }
    }

    fn today(&self, _env: Option<&Env>) -> R<Date> {
        self.0
            .today
            .ok_or_else(|| Exc::not_lowered("the current day"))
    }

    fn language(&self) -> R<Option<Rc<str>>> {
        if self.live().is_none() {
            return Ok(None);
        }
        let sql = "SELECT p.lang FROM res_users u JOIN res_partner p ON p.id = u.partner_id WHERE u.id = %s";
        let user = Value::list(vec![Value::Int(self.0.user)]);
        match self.ask(sql, &user)?.into_iter().flatten().next() {
            Some(Value::Str(language)) if !language.is_empty() => Ok(Some(language)),
            _ => Ok(None),
        }
    }

    /// An addon is installed when the database says so. Without a database
    /// everything that is compiled is.
    fn installed(&self, part: &str) -> R<bool> {
        if self.live().is_none() {
            return Ok(true);
        }
        if self.0.installed.get().is_none() {
            let sql = "SELECT name FROM ir_module_module WHERE state = 'installed' ORDER BY name";
            let names = self.ask(sql, &Value::None)?;
            let names = names.into_iter().flatten();
            let names = names.filter_map(|name| match name {
                Value::Str(name) => Some(name.to_string()),
                _ => None,
            });
            let _ = self.0.installed.set(names.collect());
        }
        Ok(self.0.installed.get().is_some_and(|all| all.contains(part)))
    }

    fn has_model(&self, model: &str) -> R<bool> {
        if self.0.registry.models().any(|known| known == model) {
            return Ok(true);
        }
        // The registry has the models whose fields are worked with. Which others
        // there are, the database says.
        if self.live().is_none() {
            return Ok(false);
        }
        const ALL: &str = "models";
        let all = match self.noted(ALL, 0) {
            Some(all) => all,
            None => {
                let mut all = Dict::default();
                let rows = self.ask("SELECT model FROM ir_model", &Value::list(Vec::new()))?;
                for name in rows.into_iter().flatten() {
                    all.insert(name, Value::None)?;
                }
                let all = Value::dict(all);
                self.note(ALL, 0, all.clone());
                all
            }
        };
        Ok(all.with_dict(|all| all.get(&Value::str(model)).is_some()))
    }

    /// The options of a server that runs no tests and is not being developed.
    fn option(&self, name: &str) -> R {
        match name {
            "test_enable" => Ok(Value::Bool(false)),
            "dev_mode" => Ok(Value::list(Vec::new())),
            _ => Err(Exc::not_lowered(format!("the option {name} of the server"))),
        }
    }

    fn translation(&self, module: &str, language: &str, term: &str) -> R<Option<Rc<str>>> {
        let Some(texts) = self.0.texts else {
            return Err(Exc::not_lowered(format!("texts in {language}")));
        };
        // What is no addon is translated with `base`.
        let addon = module.strip_prefix("odoo.addons.");
        let addon = addon.and_then(|rest| rest.split('.').next());
        Ok(texts(addon.unwrap_or("base"), language, term).map(Rc::from))
    }

    /// The database's clock, which is the one of the transaction.
    fn now(&self, zone: Option<&Value>) -> R<DateTime> {
        let sql = "SELECT to_char(now() AT TIME ZONE %s, 'YYYY-MM-DD HH24:MI:SS.US')";
        let zone = zone.cloned().unwrap_or_else(|| Value::str("UTC"));
        let now = self.ask(sql, &Value::list(vec![zone]))?;
        match now.into_iter().flatten().next() {
            Some(Value::Str(now)) => DateTime::parse(&now),
            _ => Err(Exc::not_lowered("the current time")),
        }
    }

    fn env_attr(&self, env: &Env, name: &str) -> R {
        let env = Rc::new(env.clone());
        let store = self.clone();
        // `env.is_protected(field, record)` and `env.add_to_compute(field, records)`.
        let place = |args: &Args| -> R<(Rc<str>, Rc<Records>)> {
            match &*args.pos {
                [Value::Field(f), Value::Records(r)] => Ok((Rc::clone(&f.1), Rc::clone(r))),
                _ => Err(Exc::type_error("a field and records are needed")),
            }
        };
        match name {
            "company" => Ok(single(
                "res.company",
                env.company.unwrap_or(self.0.company),
                &env,
            )),
            // The user is read as a superuser reads it.
            "user" => {
                let sudo = Rc::new(Env {
                    su: true,
                    ..(*env).clone()
                });
                Ok(single("res.users", env.user.unwrap_or(self.0.user), &sudo))
            }
            // Those that the context allows, with the one that `with_company` puts
            // first. Without any it would be those of the user.
            "companies" => {
                let allowed = env.context.get(&Value::str("allowed_company_ids"));
                let allowed = allowed.filter(|ids| ids.truthy());
                let allowed = allowed.map_or(Ok(Vec::new()), |ids| iter(ids)?.collect())?;
                let mut ids: Vec<i64> = env.company.into_iter().collect();
                for id in allowed {
                    match id {
                        Value::Int(id) if !ids.contains(&id) => ids.push(id),
                        Value::Int(_) => {}
                        _ => return Err(Exc::type_error("a company is given by its id")),
                    }
                }
                if ids.is_empty() {
                    return Err(Exc::not_lowered("env.companies without a context"));
                }
                Ok(Value::records("res.company", ids, env))
            }
            "uid" => Ok(Value::Int(env.user.unwrap_or(self.0.user))),
            "is_superuser" => Ok(func(name, move |_, _| Ok(Value::Bool(env.su)))),
            "is_admin" | "is_system" => {
                let method = format!("_{name}");
                Ok(func(name, move |ctx, _| {
                    if env.su {
                        return Ok(Value::Bool(true));
                    }
                    let user = env.user.unwrap_or(store.0.user);
                    store.run_on(ctx, "res.users", vec![user], &method, &env)
                }))
            }
            // By its name, for `now`.
            "tz" if self.live().is_some() => {
                let given = env.context.get(&Value::str("tz")).cloned();
                if let Some(zone) = given.filter(Value::truthy) {
                    return Ok(zone);
                }
                let sql = "SELECT p.tz FROM res_users u JOIN res_partner p ON p.id = u.partner_id WHERE u.id = %s";
                let own = self.ask(
                    sql,
                    &Value::list(vec![Value::Int(env.user.unwrap_or(self.0.user))]),
                )?;
                let own = own.into_iter().flatten().next().filter(Value::truthy);
                Ok(own.unwrap_or_else(|| Value::str("UTC")))
            }
            "cr" => Ok(single(CURSOR, 1, &env)),
            "registry" => Ok(single(POOL, 1, &env)),
            "lang" => {
                let lang = env.context.get(&Value::str("lang")).cloned();
                Ok(lang.filter(Value::truthy).unwrap_or(Value::None))
            }
            "cache" => Ok(single(CACHE, 1, &env)),
            "execute_query" | "execute_query_dict" if self.live().is_some() => {
                let named = name == "execute_query_dict";
                Ok(func("execute_query", move |ctx, args| match &*args.pos {
                    [sql] => store.answer_query(ctx, sql, named, &env),
                    _ => Err(Exc::type_error("execute_query() takes SQL")),
                }))
            }
            // The record of an external id.
            "ref" if self.live().is_some() => Ok(func(name, move |_, args| {
                let Some(Value::Str(of)) = args.pos.first() else {
                    return Err(Exc::type_error("ref() takes an external id"));
                };
                let (module, own) = of.split_once('.').unwrap_or(("", of));
                let sql = "SELECT model, res_id FROM ir_model_data WHERE module = %s AND name = %s";
                let given = Value::list(vec![Value::str(module), Value::str(own)]);
                let what = match store.ask(sql, &given)?.first().map(Vec::as_slice) {
                    Some([Value::Str(model), Value::Int(id)]) if store.is_there(model, *id)? => {
                        return Ok(single(model, *id, &env));
                    }
                    Some(_) => {
                        format!("No record found for unique ID {of}. It may have been deleted.")
                    }
                    None => format!("External ID not found in the system: {of}"),
                };
                let raises = args.pos.get(1).or(by_name(&args, "raise_if_not_found"));
                match raises.is_none_or(Value::truthy) {
                    true => Err(Exc::new("ValueError", what)),
                    false => Ok(Value::None),
                }
            })),
            "flush_all" => Ok(func(name, move |ctx, _| {
                store.flush_all(ctx, &env).map(|()| Value::None)
            })),
            "invalidate_all" if self.live().is_some() => Ok(func(name, move |ctx, mut args| {
                let flush = args.pos.pop().or(by_name(&args, "flush").cloned());
                if flush.is_none_or(|flush| flush.truthy()) {
                    store.flush_all(ctx, &env)?;
                }
                for model in store.0.registry.models() {
                    store.with_live(|live| store.renew(live, model, None, None))?;
                }
                Ok(Value::None)
            })),
            "protecting" => Ok(func(name, move |_, args| {
                let places = held_places(&args)?;
                let (store, held) = (store.clone(), Rc::new(RefCell::new(Vec::new())));
                let (store_, held_) = (store.clone(), Rc::clone(&held));
                Ok(context::leaving(
                    move |_| {
                        let mut protected = store.0.protected.borrow_mut();
                        let new = places.into_iter().filter(|p| protected.insert(p.clone()));
                        held.borrow_mut().extend(new);
                        Ok(())
                    },
                    move |_| {
                        for place in held_.take() {
                            store_.0.protected.borrow_mut().remove(&place);
                        }
                        Ok(())
                    },
                ))
            })),
            // `env.protected(field)`: the records whose value of it is held.
            "protected" => Ok(func(name, move |_, args| {
                let [Value::Field(field)] = &*args.pos else {
                    return Err(Exc::type_error("protected() takes a field"));
                };
                let held = store.0.protected.borrow();
                let of = |(model, _, name): &&Place| **model == *field.0 && **name == *field.1;
                let ids = held.iter().filter(of).map(|(_, id, _)| *id).collect();
                Ok(Value::records(&field.0, ids, Rc::clone(&env)))
            })),
            "is_protected" => Ok(func(name, move |_, args| {
                let (field, r) = place(&args)?;
                let held = store.0.protected.borrow();
                Ok(Value::Bool(r.ids.iter().any(|id| {
                    held.contains(&(r.model.to_string(), *id, field.to_string()))
                })))
            })),
            "add_to_compute" => Ok(func(name, move |_, args| {
                let (field, r) = place(&args)?;
                for id in r.ids.iter() {
                    store.add_to_compute(&r.model, *id, &field);
                }
                store.give_turns(&r.model, &[]);
                Ok(Value::None)
            })),
            "remove_to_compute" => Ok(func(name, move |_, args| {
                let (field, r) = place(&args)?;
                for id in r.ids.iter() {
                    store.remove_to_compute(&r.model, *id, &field)?;
                }
                Ok(Value::None)
            })),
            _ => Err(Exc::not_lowered(format!("env.{name}"))),
        }
    }

    fn call(&self, ctx: &Ctx, records: &Records, name: &str, mut args: Args) -> R {
        if &*records.model == CACHE {
            return match (name, &*args.pos) {
                ("contains", [Value::Records(r), Value::Field(f)]) => {
                    let held =
                        |id: &i64| self.slot(&r.model, *id, &f.1).is_some_and(|s| !s.stale());
                    Ok(Value::Bool(r.ids.iter().all(held)))
                }
                _ => Err(Exc::not_lowered(format!("env.cache.{name}()"))),
            };
        }
        if (&*records.model, name) == (SAVEPOINT, "rollback") {
            self.roll_back(ctx, *records.ids == [FLUSHING])?;
            return Ok(Value::None);
        }
        if &*records.model == POOL && matches!(name, "unaccent" | "unaccent_python") {
            let sql = "SELECT 1 FROM pg_proc WHERE proname = 'unaccent' AND pronamespace = current_schema::regnamespace AND pronargs = 1";
            return match (self.ask(sql, &Value::None)?.is_empty(), args.pos.pop()) {
                (true, Some(value)) => Ok(value),
                _ => Err(Exc::not_lowered("a database with unaccent()")),
            };
        }
        if &*records.model == CURSOR {
            return self.cursor(ctx, name, &args);
        }
        // What Odoo's registry works out of what it is told here.
        if (&*records.model, name) == (POOL, "get_field_trigger_tree") {
            let class = ruff_python_polyfill::class::named(ctx, "odoo.orm.registry.Registry")?;
            let method = ops::attr(ctx, &class, "get_field_trigger_tree")?;
            let mut given = Args::new().pos(single(POOL, 1, &records.env));
            given.pos.extend(args.pos);
            given.kw = args.kw;
            return ruff_python_polyfill::call::call(ctx, &method, given);
        }
        if let Some(answer) = self.answer(&records.model, name) {
            return answer(self, ctx, records, args);
        }
        self.orm(ctx, records, name, args)
    }

    fn function(&self, ctx: &Ctx, name: &str, args: Args) -> R {
        match self.0.functions.get(name) {
            Some(function) => function(self, ctx, args),
            None => Err(Exc::not_lowered(format!("{name}()"))),
        }
    }

    fn call_super(&self, ctx: &Ctx, records: &Records, name: &str, args: Args) -> R {
        self.orm(ctx, records, name, args)
    }
}

/// What `env.protecting(fields, records)` or `env.protecting(pairs)` names.
fn held_places(args: &Args) -> R<Vec<Place>> {
    let pairs = match &*args.pos {
        [_, Value::Records(_)] => vec![Value::tuple(args.pos.clone())],
        [pairs] => iter(pairs)?.collect()?,
        _ => return Err(Exc::type_error("protecting() takes fields and records")),
    };
    let mut places = Vec::new();
    for pair in pairs {
        let mut pair = ops::unpack(&pair, 2)?;
        let (Some(fields), Some(Value::Records(records))) = (pair.next(), pair.next()) else {
            return Err(Exc::type_error("fields and records are needed"));
        };
        for field in iter(&fields)?.collect()? {
            let Value::Field(field) = field else {
                return Err(Exc::type_error("a field is needed"));
            };
            let ids = records.ids.iter();
            places.extend(ids.map(|id| (records.model.to_string(), *id, field.1.to_string())));
        }
    }
    Ok(places)
}

/// A row of a query, as a dictionary.
fn by_column(names: &[String], row: &[Column]) -> R {
    let mut dict = Dict::default();
    for (name, cell) in names.iter().zip(row) {
        dict.insert(Value::str(name.as_str()), cell.value()?)?;
    }
    Ok(Value::dict(dict))
}

/// `clean_context`: a default is for the record that is made, and for nothing else.
fn without_defaults(context: &Rc<Dict>) -> Rc<Dict> {
    let is_default = |key: &Value| matches!(key, Value::Str(key) if key.starts_with("default_"));
    if !context.map.keys().any(|key| is_default(&key.0)) {
        return Rc::clone(context);
    }
    let mut context = (**context).clone();
    context.map.retain(|key, _| !is_default(&key.0));
    Rc::new(context)
}

/// `env(su=True)`, as `sudo()` of a record gives it.
fn sudo(env: &Rc<Env>) -> Rc<Env> {
    if env.su {
        return Rc::clone(env);
    }
    Rc::new(Env {
        su: true,
        context: without_defaults(&env.context),
        ..(**env).clone()
    })
}

/// Ids that are written to a many2many are all that it has afterwards, where
/// commands change what it has.
fn instead(value: Value) -> R {
    let ids = match &value {
        Value::Tuple(ids) => ids.to_vec(),
        Value::List(all) => {
            let all = all.borrow();
            match all.first() {
                None | Some(Value::Tuple(_) | Value::List(_)) => return Ok(value.clone()),
                Some(_) => all.to_vec(),
            }
        }
        _ => return Ok(value),
    };
    let set = vec![Value::Int(6), Value::Int(0), Value::list(ids)];
    Ok(Value::list(vec![Value::tuple(set)]))
}

/// `field.convert_to_write(value, record)`: a record as its id, several as a
/// command.
fn to_write(field: &Field, value: &Value) -> Value {
    match (field.kind.as_str(), value) {
        ("many2one", Value::Records(r)) => r
            .ids
            .first()
            .map_or(Value::Bool(false), |id| Value::Int(*id)),
        ("one2many" | "many2many", Value::Records(r)) => {
            let ids = Value::list(r.ids.iter().map(|id| Value::Int(*id)).collect());
            Value::list(vec![Value::tuple(vec![Value::Int(6), Value::Int(0), ids])])
        }
        (_, value) => value.clone(),
    }
}

/// What the `id` of a record that is not stored is an object of, and which of
/// its attributes has the number that such a record has here.
const NEW_ID: &str = "odoo.orm.identifiers.NewId";
const NUMBER: &str = "number of od-orm";

fn number_of(id: &Value) -> Option<i64> {
    match id {
        Value::Instance(new) if new.class.name == NEW_ID => match new.attrs.borrow().get(NUMBER) {
            Some(Value::Int(id)) => Some(*id),
            _ => None,
        },
        _ => None,
    }
}

/// The model of a recordset.
fn model_of(records: &Value) -> &str {
    match records {
        Value::Records(records) => &records.model,
        _ => "",
    }
}

/// By the name of a field, the rows that say something of it.
type OfFields = HashMap<String, Vec<Vec<Value>>>;

fn by_name<'a>(args: &'a Args, name: &str) -> Option<&'a Value> {
    args.kw.iter().find(|(n, _)| &**n == name).map(|(_, v)| v)
}

/// Fields that every record has of its own.
const OWN: &[&str] = &["create_date", "create_uid", "id", "write_date", "write_uid"];

impl Store {
    /// The environment of whatever nobody gave one.
    pub fn env(&self) -> Rc<Env> {
        Rc::clone(&self.0.env.borrow())
    }

    /// Add to the context of the session what is known of its user, as Odoo's
    /// `res.users.context_get()` says it. What the session was given stays.
    pub fn know_user(&self, of_user: &Dict) -> R<()> {
        let env = self.env();
        let mut context = of_user.clone();
        ops::update(&mut context, &Value::dict((*env.context).clone()))?;
        *self.0.env.borrow_mut() = Rc::new(Env {
            context: Rc::new(context),
            ..(*env).clone()
        });
        Ok(())
    }

    /// `registry._field_triggers`: for a field, the fields that depend on it, by
    /// the path of relations that leads to it.
    fn field_triggers(&self) -> R {
        if let Some(known) = self.0.field_triggers.get() {
            return Ok(known.clone());
        }
        let of = |model: &str, name: &str| Value::Field(Rc::new((model.into(), name.into())));
        let mut all = Dict::default();
        for (model, name, dependents) in self.0.registry.all_dependents() {
            let mut paths = Dict::default();
            for dependent in dependents {
                let (mut at, mut path) = (dependent.model.as_str(), Vec::new());
                for part in &dependent.path {
                    path.push(of(at, part));
                    at = &self.known(at, part)?.comodel;
                }
                // From the field that changed to the one that depends on it.
                path.reverse();
                let path = Value::tuple(path);
                let field = of(&dependent.model, &dependent.field);
                match paths.get(&path) {
                    Some(Value::List(known)) => known.borrow_mut().push(field),
                    _ => paths.insert(path, Value::list(vec![field]))?,
                }
            }
            all.insert(of(model, name), Value::dict(paths))?;
        }
        let new = || Value::dict(all);
        Ok(self.0.field_triggers.get_or_init(new).clone())
    }

    /// `registry.field_inverses`: for a many2one, the one2many fields that are
    /// its other side, and the other way round.
    fn field_inverses(&self) -> R {
        if let Some(known) = self.0.field_inverses.get() {
            return Ok(known.clone());
        }
        let of = |model: &str, name: &str| Value::Field(Rc::new((model.into(), name.into())));
        // A field without an inverse has none, instead of being an error.
        let mut all = Dict {
            factory: Some(Value::Builtin("tuple")),
            ..Dict::default()
        };
        for model in self.0.registry.models() {
            for (name, field) in self.0.registry.fields(model) {
                // Some only have what is computed, and nothing leads back to them.
                if field.kind != "one2many" || field.inverse_name.is_empty() {
                    continue;
                }
                let one = of(&field.comodel, &field.inverse_name);
                let back = self.0.registry.field(&field.comodel, &field.inverse_name);
                // A number beside the name of a model is not set by its other side.
                if back.is_none_or(|back| back.kind != "integer") {
                    all.insert(of(model, name), Value::list(vec![one.clone()]))?;
                }
                match all.get(&one) {
                    Some(Value::List(known)) => known.borrow_mut().push(of(model, name)),
                    _ => all.insert(one, Value::list(vec![of(model, name)]))?,
                }
            }
        }
        let new = || Value::dict(all);
        Ok(self.0.field_inverses.get_or_init(new).clone())
    }

    /// `registry.not_null_fields`: the required ones whose column holds no NULL.
    fn not_null_fields(&self, ctx: &Ctx) -> R {
        if let Some(known) = self.0.not_null_fields.get() {
            return Ok(known.clone());
        }
        let sql = "SELECT c.relname, a.attname FROM pg_attribute a JOIN pg_class c ON a.attrelid = c.oid
            WHERE c.relnamespace = current_schema::regnamespace AND a.attnotnull = true AND a.attnum > 0";
        let columns: BTreeSet<(String, String)> = self
            .ask(sql, &Value::None)?
            .iter()
            .filter_map(|row| match &**row {
                [Value::Str(table), Value::Str(column)] => {
                    Some((table.to_string(), column.to_string()))
                }
                _ => None,
            })
            .collect();
        let mut all = Vec::new();
        let of = |model: &str, name: &str| Value::Field(Rc::new((model.into(), name.into())));
        all.extend(self.0.registry.models().map(|model| of(model, "id")));
        for (model, name) in self.0.registry.required() {
            let place = (self.0.registry.table(model), name.to_owned());
            if columns.contains(&place) {
                all.push(of(model, name));
            }
        }
        let all = builtins::call(ctx, "set", Args::new().pos(Value::list(all)))?;
        Ok(self.0.not_null_fields.get_or_init(|| all).clone())
    }

    fn field_computed(&self) -> R {
        if let Some(known) = self.0.field_computed.get() {
            return Ok(known.clone());
        }
        let registry = &self.0.registry;
        let mut all = Dict::default();
        for model in registry.models() {
            let of = |name: &str| Value::Field(Rc::new((model.into(), name.into())));
            for (name, field) in registry
                .fields(model)
                .filter(|(_, f)| !f.compute.is_empty() || !f.related.is_empty())
            {
                // A related field is computed alone.
                let group = match field.compute.is_empty() {
                    true => vec![of(name)],
                    false => {
                        let group = registry.computed_by(model, &field.compute);
                        group.map(|(other, _)| of(other)).collect()
                    }
                };
                all.insert(of(name), Value::list(group))?;
            }
        }
        Ok(self
            .0
            .field_computed
            .get_or_init(|| Value::dict(all))
            .clone())
    }

    /// `registry.field_depends`: by field, the paths that its computation reads.
    fn field_depends(&self) -> R {
        if let Some(known) = self.0.field_depends.get() {
            return Ok(known.clone());
        }
        let mut all = Dict {
            factory: Some(Value::Builtin("tuple")),
            ..Dict::default()
        };
        for model in self.0.registry.models() {
            for (name, field) in self.0.registry.fields(model) {
                if !field.depends.is_empty() {
                    let paths = field.depends.iter();
                    let paths = paths.map(|path| Value::str(path.join("."))).collect();
                    let of = Value::Field(Rc::new((model.into(), name.into())));
                    all.insert(of, Value::tuple(paths))?;
                }
            }
        }
        let new = || Value::dict(all);
        Ok(self.0.field_depends.get_or_init(new).clone())
    }

    /// `model._onchange_methods`: by field, what is called when a form changed
    /// it, in Odoo's order.
    fn onchange_methods(&self, model: &str) -> R {
        if let Some(known) = self.0.onchange_methods.borrow().get(model) {
            return Ok(known.clone());
        }
        let unknown = || Exc::not_lowered(format!("{model}._onchange_methods"));
        let text = self.0.registry.attribute(model, "_onchange");
        let text = text.filter(|text| !text.is_empty()).unwrap_or("{}");
        let by_field: BTreeMap<String, Vec<String>> =
            serde_json::from_str(text).map_err(|_| unknown())?;
        let mut methods: BTreeMap<String, Value> = BTreeMap::new();
        let mut all = Dict::default();
        for (field, names) in by_field {
            let of = names.into_iter().map(|name| match &*name {
                // `change_default=True`: the defaults for that value of it.
                "" => self.defaults_after(&field),
                _ => {
                    let new = || {
                        let method = name.clone();
                        func(&name, move |ctx, args| {
                            let record = args.pos.first().unwrap_or(&Value::None);
                            let found = ctx.method(model_of(record), &method);
                            let found = found.ok_or_else(|| Exc::not_lowered(method.clone()))?;
                            (found.f)(ctx, args)
                        })
                    };
                    // One that several fields call is the same.
                    methods.entry(name.clone()).or_insert_with(new).clone()
                }
            });
            let of = Value::list(of.collect());
            all.insert(Value::str(field.as_str()), of)?;
        }
        let all = Value::dict(all);
        let mut known = self.0.onchange_methods.borrow_mut();
        known.insert(model.to_owned(), all.clone());
        Ok(all)
    }

    /// What Odoo calls after a change of a field with `change_default=True`. It
    /// is nothing where nobody set a default for the value; those that somebody
    /// did are not given here.
    fn defaults_after(&self, field: &str) -> Value {
        // The store keeps this function, which so must not keep the store.
        let (store, field) = (Rc::downgrade(&self.0), field.to_owned());
        func("onchange_default", move |ctx, args| {
            let store = store.upgrade().map(Self);
            let store = store.ok_or_else(|| Exc::type_error("the store is gone"))?;
            let Some(Value::Records(record)) = args.pos.first() else {
                return Err(Exc::type_error("onchange_default() takes a record"));
            };
            let of = Rc::new((Rc::clone(&record.model), Rc::from(field.as_str())));
            let of = Value::Field(of);
            let value = store.field(ctx, record, &field)?;
            let given = Args::new().pos(value).pos(args.pos[0].clone());
            let value = ops::call_method(ctx, &of, "convert_to_write", given)?;
            let value = ruff_python_polyfill::format::shown(&value)?;
            let given = [&*record.model, &format!("{field}={value}")].map(Value::str);
            let set = store.ask(
                "SELECT 1 FROM ir_default d JOIN ir_model_fields f ON d.field_id = f.id
                  WHERE f.model = %s AND d.condition = %s LIMIT 1",
                &Value::tuple(given.to_vec()),
            )?;
            match set.is_empty() {
                true => Ok(Value::None),
                false => Err(Exc::not_lowered(format!(
                    "the defaults for {field}={value}"
                ))),
            }
        })
    }

    /// The ORM's own `create`, `write` and `unlink`, as `super()` reaches them
    /// from an answer or a compiled method that wraps one.
    pub fn orm(&self, ctx: &Ctx, records: &Records, name: &str, args: Args) -> R {
        let given = args.pos.first();
        // Odoo's own check of who may do it, where Odoo makes it.
        let may = |records: &Records, operation: &str| {
            // Odoo's method asks nothing for a superuser.
            if records.env.su {
                return Ok(());
            }
            let records = Value::Records(Rc::new(records.clone()));
            let operation = Args::new().pos(Value::str(operation));
            ops::call_method(ctx, &records, "check_access", operation).map(drop)
        };
        let none = || Records {
            ids: Rc::from([]),
            ..records.clone()
        };
        let made = |made: Value| {
            if let Value::Records(made) = &made {
                may(made, "create")?;
            }
            Ok(made)
        };
        match (name, given) {
            // Below the method of a model, which [`Self::prepared`] asks.
            (PREPARE, Some(Value::List(all))) => {
                let all = all.borrow().clone();
                let of_each = self.prepare(ctx, &records.model, &all, &records.env)?;
                let (given, stored): (Vec<_>, Vec<_>) = of_each.into_iter().unzip();
                self.0.given.replace(given);
                Ok(Value::list(stored))
            }
            ("create", Some(Value::List(all))) if all.borrow().is_empty() => {
                Ok(Value::Records(Rc::new(none())))
            }
            ("create", Some(Value::List(all))) => {
                let all = all.borrow().clone();
                may(&none(), "create")?;
                made(self.create_all(ctx, records, &all)?)
            }
            ("create", Some(values)) => {
                may(&none(), "create")?;
                made(self.create_all(ctx, records, std::slice::from_ref(values))?)
            }
            ("write", Some(_)) if records.ids.is_empty() => Ok(Value::Bool(true)),
            ("write", Some(values)) => {
                may(records, "write")?;
                self.wrote(records)?;
                self.write_all(ctx, records, values)?;
                Ok(Value::Bool(true))
            }
            ("unlink", None) if records.ids.is_empty() => Ok(Value::Bool(true)),
            ("unlink", None) => {
                may(records, "unlink")?;
                for check in self.0.registry.deletions(&records.model) {
                    let ids = records.ids.to_vec();
                    self.run_on(ctx, &records.model, ids, check, &records.env)?;
                }
                // Odoo writes everything out before it deletes.
                self.flush_all(ctx, &records.env)?;
                if let Some(live) = self.live() {
                    for id in records.ids.iter() {
                        self.is_there(&records.model, *id)?;
                    }
                    // What depends on them in any way is computed again, once
                    // they are gone.
                    let names = self.0.registry.fields(&records.model);
                    let names: Vec<Rc<str>> = names.map(|(name, _)| name.into()).collect();
                    self.protecting(&records.model, &records.ids, &names, || {
                        let names: Vec<&str> = names.iter().map(|name| &**name).collect();
                        self.all_changed_together(&records.model, &records.ids, &names);
                        // What is searched for is found only while they are there.
                        self.settle_later(ctx, live, true)
                    })?;
                    let gone = records.ids.iter();
                    gone.for_each(|id| self.unlink(&records.model, *id));
                    self.delete(ctx, live, &records.model, &records.ids, &records.env)?;
                    return Ok(Value::Bool(true));
                }
                // A refusal comes before anything is gone.
                let left = self.left(&records.model, &records.ids)?;
                records
                    .ids
                    .iter()
                    .for_each(|id| self.unlink(&records.model, *id));
                for (model, id, name) in left {
                    self.load_null(&model, id, &name);
                }
                // And forgets everything it knew.
                self.read_again(ctx, &records.model)?;
                Ok(Value::Bool(true))
            }
            ("default_get", Some(names)) if self.live().is_some() => {
                self.default_get(ctx, records, names)
            }
            // Defaults are given or computed when the record is made.
            ("default_get", Some(_)) => Ok(Value::dict(Dict::default())),
            ("copy_data", given) => {
                self.copy_data(ctx, records, given.or(by_name(&args, "default")))
            }
            ("copy", given) => {
                let given = given.or(by_name(&args, "default")).cloned();
                let given = Args::new().pos(given.unwrap_or(Value::None));
                let one = Value::Records(Rc::new(records.clone()));
                let all = ops::call_method(ctx, &one, "copy_data", given)?;
                // On the records themselves, which `create` may look at.
                ops::call_method(ctx, &one, "create", Args::new().pos(all))
            }
            // A record that is not stored: only what it is given is of use.
            // Below what a model adds to it: the method that computes the field.
            ("_compute_field_value", Some(Value::Field(of))) => {
                let field = self.known(&of.0, &of.1)?;
                if !field.related.is_empty() {
                    for id in records.ids.iter() {
                        self.related(ctx, &records.model, *id, field, &records.env)?;
                    }
                    return Ok(Value::None);
                }
                self.run_on(
                    ctx,
                    &records.model,
                    records.ids.to_vec(),
                    &field.compute,
                    &records.env,
                )
            }
            ("new", Some(values)) => {
                let given = |at: usize, name| args.pos.get(at).or(by_name(&args, name));
                let origin = match given(1, "origin") {
                    Some(Value::Records(origin)) => origin.ids.first().copied(),
                    _ => None,
                };
                let reference = given(2, "ref").filter(|r| !r.is_none()).cloned();
                // Without Odoo's own method, as under a few rules alone.
                let own = self.can_compute(ctx, &records.model, "_update_cache");
                if !own && origin.is_none() && reference.is_none() {
                    let (model, env) = (&*records.model, &records.env);
                    let id = self.unstored(ctx, model, values, env, &mut Vec::new())?;
                    return Ok(single(model, id, env));
                }
                self.new_for(ctx, records, values, origin, reference)
            }
            ("exists", None) if self.live().is_some() => {
                let mut kept = Vec::new();
                for id in records.ids.iter() {
                    if self.is_there(&records.model, *id)? {
                        kept.push(*id);
                    }
                }
                Ok(Value::records(
                    &records.model,
                    kept,
                    Rc::clone(&records.env),
                ))
            }
            ("exists", None) => {
                // A record that is not stored exists as well.
                let there = self.all_ids(&records.model);
                let ids = records
                    .ids
                    .iter()
                    .copied()
                    .filter(|id| there.contains(id))
                    .collect();
                Ok(Value::records(&records.model, ids, Rc::clone(&records.env)))
            }
            // `fields_get(names, attributes)`: of each field what its
            // `_description_` members say, which is `Field.get_description`.
            // Without `attributes` Odoo gives all of a description. Here it is
            // these four, and whoever reads another finds none.
            ("fields_get", names) if self.live().is_some() => {
                // All fields, in the order that they are declared in.
                let all = || {
                    let names = self.field_names(&records.model);
                    let names = names.iter().flat_map(|names| names.iter());
                    Value::list(names.map(|name| Value::Str(Rc::clone(name))).collect())
                };
                // Odoo gives all of them also for a list that is empty. Those who
                // give one look up in the answer what is in the list, and it
                // is not worth a question to the database for each field.
                let names = names.or(by_name(&args, "allfields"));
                let names = names.filter(|names| !names.is_none()).cloned();
                let names = &names.unwrap_or_else(all);
                let wanted = args.pos.get(1).or(by_name(&args, "attributes"));
                let wanted = match wanted {
                    Some(wanted) if !wanted.is_none() => iter(wanted)?.collect()?,
                    _ => ["type", "string", "selection", "currency_field"]
                        .map(Value::str)
                        .to_vec(),
                };
                let env = Value::Env(Rc::clone(&records.env));
                let mut all = Dict::default();
                for name in iter(names)?.collect()? {
                    let of: Rc<str> = text(&name)?;
                    // Every model has an id, which its table of fields leaves out.
                    let kind = match &*of {
                        "id" => "",
                        name => &self.known(&records.model, name)?.kind,
                    };
                    let field = Value::Field(Rc::new((Rc::clone(&records.model), Rc::clone(&of))));
                    let mut one = Dict::default();
                    for attribute in &wanted {
                        let member = format!("_description_{}", text(attribute)?);
                        // The label is the database's, and so are those of
                        // what can be selected.
                        let selects = kind == "selection";
                        if member == "_description_string"
                            || (member == "_description_selection" && selects)
                        {
                            let env = Args::new().pos(env.clone());
                            let label = self.field_call(ctx, &records.model, &of, &member, env)?;
                            one.insert(attribute.clone(), label)?;
                            continue;
                        }
                        let given = Args::new().pos(field.clone());
                        let given = given.pos(Value::str(member)).pos(Value::None);
                        let mut value = builtins::call(ctx, "getattr", given)?;
                        // One that a field has not, and one that is None,
                        // are both left out.
                        let callable = Args::new().pos(value.clone());
                        if builtins::call(ctx, "callable", callable)?.truthy() {
                            let env = Args::new().pos(env.clone());
                            value = ruff_python_polyfill::call::call(ctx, &value, env)?;
                        }
                        if !matches!(value, Value::None) {
                            one.insert(attribute.clone(), value)?;
                        }
                    }
                    all.insert(name, Value::dict(one))?;
                }
                Ok(Value::dict(all))
            }
            // A search finds records, which are read when somebody asks.
            ("_determine_fields_to_fetch", _) => Ok(Value::list(Vec::new())),
            // There is no database behind the records to fetch from or flush to.
            ("flush_model" | "flush_recordset", names) if self.live().is_some() => {
                let names = self.names_of(names.or(by_name(&args, "fnames")))?;
                let ids = (name == "flush_recordset").then_some(&*records.ids);
                self.flush_on(ctx, &records.model, ids, names.as_deref(), &records.env)?;
                Ok(Value::None)
            }
            // The database is asked again, once it knows everything.
            ("invalidate_model" | "invalidate_recordset", names) if self.live().is_some() => {
                let names = self.names_of(names.or(by_name(&args, "fnames")))?;
                let ids = (name == "invalidate_recordset").then_some(&*records.ids);
                if ids.is_some_and(<[i64]>::is_empty) {
                    return Ok(Value::None);
                }
                if by_name(&args, "flush").is_none_or(Value::truthy) {
                    self.flush_on(ctx, &records.model, ids, names.as_deref(), &records.env)?;
                }
                self.with_live(|live| self.renew(live, &records.model, ids, names.as_deref()))?;
                // And what leads back to a list, of whomever.
                let fields = self.0.registry.fields(&records.model);
                let lists = fields.filter(|(name, field)| {
                    field.kind == "one2many"
                        && names
                            .as_ref()
                            .is_none_or(|names| names.iter().any(|n| **n == **name))
                });
                for (_, list) in lists {
                    let back = [Rc::from(list.inverse_name.as_str())];
                    self.flush_fields(ctx, &list.comodel, &back, &records.env)?;
                    self.with_live(|live| self.renew(live, &list.comodel, None, Some(&back)))?;
                }
                Ok(Value::None)
            }
            ("flush_model" | "flush_recordset", _) => self
                .flush(ctx, Some(&records.model), &records.env)
                .map(|()| Value::None),
            ("fetch" | "invalidate_recordset", _) => Ok(Value::None),
            // What depends on these fields of the records is computed again.
            ("modified", Some(names)) if !records.ids.is_empty() => {
                let names = self.names_of(Some(names))?.unwrap_or_default();
                let names: Vec<&str> = names.iter().map(|name| &**name).collect();
                self.all_changed_together(&records.model, &records.ids, &names);
                Ok(Value::None)
            }
            ("modified", Some(_)) => Ok(Value::None),
            // Which records are fetched together is nobody's business.
            ("with_prefetch", _) => Ok(Value::Records(Rc::new(records.clone()))),
            _ => Err(Exc::not_lowered(format!("{}.{name}()", records.model))),
        }
    }

    /// The names of fields that a method takes, `None` for all of them.
    fn names_of(&self, names: Option<&Value>) -> R<Option<Vec<Rc<str>>>> {
        let Some(names) = names.filter(|names| names.truthy()) else {
            return Ok(None);
        };
        let names = iter(names)?.collect()?;
        names.iter().map(text).collect::<R<_>>().map(Some)
    }

    /// Values without the commands for one2many fields, and those by name.
    fn split(&self, model: &str, values: &Value) -> R<(Value, Named)> {
        let (mut plain, mut lists) = (Dict::default(), Vec::new());
        for name in iter(values)?.collect()? {
            let name = text(&name)?;
            let key = Value::Str(Rc::clone(&name));
            let value = values
                .with_dict(|d| d.get(&key).cloned())
                .unwrap_or(Value::None);
            let field = self.known(model, &name)?;
            if field.kind == "one2many" {
                lists.push((name, value));
            } else {
                let value = match field.kind.as_str() {
                    "many2many" => instead(value)?,
                    _ => value,
                };
                plain.insert(key, value)?;
            }
        }
        Ok((Value::dict(plain), lists))
    }

    /// `records.write(values)`: every record has its values before anybody looks
    /// at one of them, which are then checked and passed on together.
    fn write_all(&self, ctx: &Ctx, records: &Records, values: &Value) -> R<()> {
        let (model, env) = (&*records.model, &records.env);
        let mut names = Vec::new();
        // What goes on to another record, and what this one has itself.
        let (mut own, mut onwards) = (Dict::default(), Vec::new());
        for name in iter(values)?.collect()? {
            let field = self.known(model, &text(&name)?)?;
            let value = values.with_dict(|d| d.get(&name).cloned());
            let value = value.unwrap_or(Value::None);
            if field.writes_on() {
                onwards.push((field, value.clone()));
            }
            if !field.writes_on() || field.stored {
                own.insert(name.clone(), value)?;
            }
            names.push(text(&name)?);
        }
        let (plain, lists) = self.split(model, &Value::dict(own))?;
        let mut inverses: Vec<(&str, &Rc<str>)> = Vec::new();
        for name in &names {
            let inverse = self.known(model, name)?.inverse.as_str();
            if !inverse.is_empty() && !inverses.iter().any(|(known, _)| *known == inverse) {
                inverses.push((inverse, name));
            }
        }
        let (mut last, mut first): (Vec<&str>, Vec<&str>) = (Vec::new(), Vec::new());
        for name in &names {
            let field = self.known(model, name)?;
            // What goes on to another record is checked once it is there, as
            // what has an inverse method is.
            match field.inverse.is_empty() && !field.writes_on() {
                true => first.push(name),
                false => last.push(name),
            }
        }
        self.protecting(model, &records.ids, &names, || {
            let began = (model.to_owned(), self.0.stamps.get());
            let before = self.0.writing.replace(Some(began));
            // What depends on any of it is told when all of it is written, also the lines:
            // they are written while what depends on the rest is as it was. Only what
            // depends on a relation is told before as well, `modified(..., before=True)`.
            if !lists.is_empty() {
                for name in iter(&plain)?.collect()? {
                    let name = text(&name)?;
                    if self.is_modifying_relations(model, &name) {
                        self.mark_all_after(model, &records.ids, &name, &Held::default());
                        self.give_turns(model, &[&name]);
                    }
                }
            }
            let told = self.told_together(model, false, |joins| {
                if records.ids.len() > 1 || !lists.is_empty() {
                    records.ids.iter().for_each(|id| joins(*id));
                }
                if let Some(joint) = &mut *self.0.joint.borrow_mut() {
                    let plain = iter(&plain)?.collect()?;
                    let plain = plain.iter().map(text).collect::<R<Vec<_>>>()?;
                    let names = plain.iter().chain(lists.iter().map(|(name, _)| name));
                    joint.given = Some(names.map(|name| name.to_string()).collect());
                }
                for id in records.ids.iter() {
                    self.assign_all(ctx, model, *id, &plain, env)?;
                }
                for (name, commands) in &lists {
                    let of = [(records.ids.to_vec().into(), commands.clone())];
                    self.command(ctx, model, name, &of, false, env)?;
                    records
                        .ids
                        .iter()
                        .for_each(|id| self.changed(model, *id, name));
                }
                Ok(())
            });
            self.0.writing.replace(before);
            told?;
            if let Some(live) = self.live() {
                self.settle_later(ctx, live, false)?;
            }
            self.validate_all(ctx, records, &first)?;
            for (inverse, first) in &inverses {
                // What is not stored and was forgotten meanwhile, as where a line was
                // deleted, is given once more.
                for name in &names {
                    let field = self.known(model, name)?;
                    if field.stored || field.inverse != **inverse || field.kind.ends_with("2many") {
                        continue;
                    }
                    let value = values.with_dict(|d| d.get(&Value::Str(Rc::clone(name))).cloned());
                    for id in records.ids.iter() {
                        let is_known = self.slot(model, *id, name).is_some_and(|s| !s.stale());
                        if let (false, Some(value)) = (is_known, &value) {
                            self.assign(ctx, model, *id, name, value, env)?;
                        }
                    }
                }
                self.inverse(ctx, model, &records.ids, first, env)?;
            }
            for (field, value) in &onwards {
                self.write_on(ctx, records, field, value)?;
            }
            Ok(())
        })?;
        self.validate_all(ctx, records, &last)?;
        let names = names.into_iter().map(Value::Str).collect();
        self.check_company(ctx, records, Some(names))
    }

    /// What a record leads to has to be of its company, where its model says so: as
    /// `_check_company_auto` has it, once all is written.
    fn check_company(&self, ctx: &Ctx, records: &Records, names: Option<Vec<Value>>) -> R<()> {
        let registry = &self.0.registry;
        if registry.attribute(&records.model, "_check_company_auto") != Some("1") {
            return Ok(());
        }
        let records = Value::Records(Rc::new(records.clone()));
        let names = names.map_or_else(Args::new, |names| Args::new().pos(Value::list(names)));
        ops::call_method(ctx, &records, "_check_company", names).map(drop)
    }

    /// Write a value of a related field where it comes from.
    fn write_on(&self, ctx: &Ctx, records: &Records, field: &Field, value: &Value) -> R<()> {
        let Some((last, relations)) = field.related.split_last() else {
            return Ok(());
        };
        for id in records.ids.iter() {
            let mut at = single(&records.model, *id, &records.env);
            for part in relations {
                let first = ops::slice(&at, &Value::None, &Value::Int(1))?;
                at = ops::getitem(ctx, &first, &Value::str(part.as_str()))?;
            }
            let at = ops::slice(&at, &Value::None, &Value::Int(1))?;
            // Odoo writes on the other record only when both are stored or
            // both are not.
            let alike = match &at {
                Value::Records(to) => to.ids.first().is_some_and(|to| (*to > 0) == (*id > 0)),
                _ => false,
            };
            if at.truthy() && alike {
                let mut values = Dict::default();
                values.insert(Value::str(last.as_str()), value.clone())?;
                ops::call_method(ctx, &at, "write", Args::new().pos(Value::dict(values)))?;
            }
        }
        Ok(())
    }

    /// Run the checks of these fields on all of the records at once.
    fn validate_all(&self, ctx: &Ctx, records: &Records, names: &[&str]) -> R<()> {
        // Records that are not stored are not checked.
        let ids: Vec<i64> = records.ids.iter().copied().filter(|id| *id > 0).collect();
        if ids.is_empty() {
            return Ok(());
        }
        let env = &sudo(&records.env);
        for check in self.0.registry.checks(&records.model, names) {
            self.run_on(ctx, &records.model, ids.clone(), check, env)?;
        }
        Ok(())
    }

    /// Make what new records add to, or write on it where it is given. Of each
    /// record the values it was given and all that it has; the answer is the
    /// same, without what only the other record has.
    fn make_parents(
        &self,
        ctx: &Ctx,
        records: &Records,
        delegates: &[&Field],
        mut of_each: Vec<(Value, Value)>,
    ) -> R<Vec<(Value, Value)>> {
        let (model, env) = (&*records.model, &records.env);
        for by in delegates {
            let (mut new, mut without) = (Vec::new(), Vec::new());
            for (at, (_, all)) in of_each.iter_mut().enumerate() {
                let (mut own, mut inherited) = (Dict::default(), Dict::default());
                for name in iter(all)?.collect()? {
                    let field = self.known(model, &text(&name)?)?;
                    let value = all.with_dict(|d| d.get(&name).cloned());
                    let value = value.unwrap_or(Value::None);
                    let passed_on = field.is_inherited() && field.related.first() == Some(&by.name);
                    if passed_on {
                        inherited.insert(name.clone(), value.clone())?;
                    }
                    if !passed_on || field.stored {
                        own.insert(name, value)?;
                    }
                }
                let inherited = Value::dict(inherited);
                let parent = own.get(&Value::str(&*by.name)).cloned();
                match parent.filter(Value::truthy) {
                    Some(parent) if inherited.truthy() => {
                        let parent =
                            self.convert_field(ctx, by, &single(model, 0, env), &parent)?;
                        ops::call_method(ctx, &parent, "write", Args::new().pos(inherited))?;
                    }
                    Some(_) => {}
                    None => {
                        new.push(inherited);
                        without.push(at);
                    }
                }
                *all = Value::dict(own);
            }
            if new.is_empty() {
                continue;
            }
            let none = Value::records(&by.comodel, Vec::new(), Rc::clone(env));
            let new = Args::new().pos(Value::list(new));
            let Value::Records(made) = ops::call_method(ctx, &none, "create", new)? else {
                return Err(Exc::type_error("create() makes records"));
            };
            for (at, id) in without.into_iter().zip(made.ids.iter()) {
                let mut own = Dict::default();
                ops::update(&mut own, &of_each[at].1)?;
                own.insert(Value::str(&*by.name), Value::Int(*id))?;
                of_each[at].1 = Value::dict(own);
            }
        }
        Ok(of_each)
    }

    /// `model._prepare_create_values(all)`: the values of each with its defaults, and
    /// with what it is stored with besides. That is computed before any of them is
    /// there, as in `_add_precomputed_values`: none sees another among the lines of
    /// the record they belong to.
    fn prepare(
        &self,
        ctx: &Ctx,
        model: &str,
        all: &[Value],
        env: &Rc<Env>,
    ) -> R<Vec<(Value, Value)>> {
        let with_defaults = |values: &Value| self.with_defaults(ctx, model, values, env);
        let given = all.iter().map(with_defaults).collect::<R<Vec<_>>>()?;
        let early = self.precomputed(ctx, model, &given, env)?;
        Ok(given.into_iter().zip(early).collect())
    }

    /// The same where the model has a method of its own on top, which can take some of
    /// the values away: what is not stored was not given either.
    fn prepared(&self, ctx: &Ctx, records: &Records, all: &[Value]) -> R<Vec<(Value, Value)>> {
        let (model, env) = (&*records.model, &records.env);
        if !self.can_compute(ctx, model, PREPARE) {
            return self.prepare(ctx, model, all, env);
        }
        let none = Value::records(model, Vec::new(), Rc::clone(env));
        let asked = Args::new().pos(Value::list(all.to_vec()));
        let stored = iter(&ops::call_method(ctx, &none, PREPARE, asked)?)?.collect()?;
        let given = self.0.given.take();
        if given.len() != stored.len() {
            return Err(Exc::not_lowered(format!("{model}.{PREPARE}()")));
        }
        let mut of_each = Vec::new();
        for (given, stored) in given.into_iter().zip(stored) {
            let mut kept = Dict::default();
            given.with_dict(|given| {
                let names = given.map.iter();
                let mut names =
                    names.filter(|(name, _)| stored.with_dict(|all| all.get(&name.0).is_some()));
                names.try_for_each(|(name, value)| {
                    kept.insert(name.0.clone(), value.clone()).map(drop)
                })
            })?;
            of_each.push((Value::dict(kept), stored));
        }
        Ok(of_each)
    }

    /// `model.create([values, ...])`.
    fn create_all(&self, ctx: &Ctx, records: &Records, all: &[Value]) -> R {
        let (model, env) = (&*records.model, &records.env);
        // All of them are there before an inverse method sees one.
        let mut made = Vec::new();
        let mut commands: Vec<(Rc<str>, Lists)> = Vec::new();
        let making = self.live().map(Live::making);
        let of_each = self.prepared(ctx, records, all)?;
        // All of what they add to is made at once.
        let prepared = match self.0.registry.delegates(model) {
            by if by.is_empty() => of_each,
            by => self.make_parents(ctx, records, &by, of_each)?,
        };
        let several = prepared.len() > 1;
        self.told_together(model, true, |joins| {
            for (values, all) in &prepared {
                let (plain, lists) = self.split(model, all)?;
                let id = match self.live() {
                    Some(live) => {
                        let id = self.next_of(live, model)?;
                        self.begin_as(model, id);
                        id
                    }
                    None => self.begin(model),
                };
                if several {
                    joins(id);
                }
                if self.live().is_some() {
                    let given = iter(&plain)?.collect()?;
                    let given = given.iter().map(text).collect::<R<Vec<_>>>()?;
                    self.giving(model, id, Some(given.into()));
                }
                let names = self.assign_all(ctx, model, id, &plain, env);
                self.giving(model, id, None);
                let mut names = names?;
                names.retain(|name| {
                    let key = Value::Str(Rc::clone(name));
                    values.with_dict(|d| d.get(&key).is_some())
                });
                if let Some(live) = self.live() {
                    self.insert(ctx, live, model, id)?;
                }
                self.begin_turns(model, id);
                for (name, list) in lists {
                    names.push(Rc::clone(&name));
                    match commands.iter_mut().find(|(known, _)| *known == name) {
                        Some((_, of)) => of.push((vec![id].into(), list)),
                        None => commands.push((name, vec![(vec![id].into(), list)])),
                    }
                }
                made.push((id, names));
            }
            Ok(())
        })?;
        drop(making);
        if let Some(live) = self.live() {
            self.settle_later(ctx, live, false)?;
        }
        self.protecting_each(model, &made, &|| {
            for (name, of) in &commands {
                self.command(ctx, model, name, of, true, env)?;
            }
            // An inverse method of several fields runs once.
            let mut inverses: Vec<(&str, &Rc<str>, Vec<i64>)> = Vec::new();
            for (id, names) in &made {
                for name in names {
                    let inverse = self.known(model, name)?.inverse.as_str();
                    if inverse.is_empty() {
                        continue;
                    }
                    match inverses.iter_mut().find(|(known, ..)| *known == inverse) {
                        Some((_, _, ids)) if ids.last() == Some(id) => {}
                        Some((_, _, ids)) => ids.push(*id),
                        None => inverses.push((inverse, name, vec![*id])),
                    }
                }
            }
            for (_, name, ids) in inverses {
                self.inverse(ctx, model, &ids, name, env)?;
            }
            Ok(())
        })?;
        for (id, names) in &made {
            self.validate_new(ctx, model, *id, names, env)?;
        }
        let ids = made.into_iter().map(|(id, _)| id).collect();
        let made = Value::records(model, ids, Rc::clone(env));
        if let Value::Records(made) = &made {
            self.check_company(ctx, made, None)?;
        }
        Ok(made)
    }

    /// The environment in which what a one2many leads to is made and written.
    fn env_of_lines(&self, field: &Field, creating: bool, env: &Env) -> R<Env> {
        let mut env = env.clone();
        let of_field = field.own.get("context").and_then(|c| c.as_object());
        if creating {
            env.context = without_defaults(&env.context);
        }
        if let Some(of_field) = of_field {
            let mut context = (*env.context).clone();
            for (key, value) in of_field {
                context.insert(Value::str(key.as_str()), decode_json(value))?;
            }
            env.context = Rc::new(context);
        }
        // `_check_sudo_commands`: what is given to some models is done in the name of
        // whoever asked, and with no more rights.
        let allowed = self
            .0
            .registry
            .attribute(&field.comodel, "_allow_sudo_commands");
        if allowed == Some("") {
            env.user = None;
            env.su = self.0.user == 1;
        }
        Ok(env)
    }

    /// `One2many.write_real`: do what the commands for a one2many say, each list
    /// of them for the records before it. Lines are updated at once; what is
    /// deleted, created and linked waits until a list is set or until the end.
    fn command(
        &self,
        ctx: &Ctx,
        model: &str,
        name: &str,
        of: &[(Rc<[i64]>, Value)],
        creating: bool,
        env: &Rc<Env>,
    ) -> R<()> {
        let field = self.known(model, name)?;
        let env = &Rc::new(self.env_of_lines(field, creating, env)?);
        let lines = |ids| Value::records(&field.comodel, ids, Rc::clone(env));
        let inverse = &*field.inverse_name;
        let cascade = self.known(&field.comodel, inverse)?.ondelete == "cascade";
        let mut waiting = Waiting::default();
        let unlink = |waiting: &mut Waiting, gone: Vec<i64>| match cascade {
            true => {
                waiting.delete.extend(gone);
                Ok(())
            }
            false => ops::setattr(ctx, &lines(gone), inverse, Value::Bool(false)),
        };
        let flush = |waiting: Waiting| -> R<()> {
            let before: Vec<Vec<i64>> = waiting
                .link
                .iter()
                .map(|(id, _)| self.lines_of(ctx, model, *id, name, env))
                .collect::<R<_>>()?;
            if !waiting.delete.is_empty() {
                let mut gone = waiting.delete;
                once(&mut gone);
                ops::call_method(ctx, &lines(gone), "unlink", Args::new())?;
            }
            if !waiting.create.is_empty() {
                let new = Args::new().pos(Value::list(waiting.create));
                ops::call_method(ctx, &lines(Vec::new()), "create", new)?;
            }
            for ((id, mut linked), before) in waiting.link.into_iter().zip(before) {
                linked.retain(|line| !before.contains(line));
                let linked = lines(linked);
                // Linking missing lines fails.
                ops::call_method(ctx, &linked, "mapped", Args::new().pos(Value::str(inverse)))?;
                let to = Value::records(model, vec![id], Rc::clone(env));
                ops::setattr(ctx, &linked, inverse, to)?;
            }
            Ok(())
        };
        // Nothing is taken away from new records before they have been given
        // something, and nothing is once they have.
        let mut may_clear = !creating;
        for (ids, commands) in of {
            let (Some(last), true) = (ids.last().copied(), commands.truthy()) else {
                continue;
            };
            for command in iter(commands)?.collect()? {
                let parts = parts(&command)?;
                match &*parts {
                    [Value::Int(0), _, values] => {
                        for id in ids.iter() {
                            let mut line = Dict::default();
                            ops::update(&mut line, values)?;
                            line.insert(Value::str(inverse), Value::Int(*id))?;
                            waiting.create.push(Value::dict(line));
                        }
                        may_clear = false;
                    }
                    [Value::Int(1), Value::Int(line), values] => {
                        let values = Args::new().pos(values.clone());
                        // What is computed of this line is computed of all of them.
                        let mut all = Vec::new();
                        for id in ids.iter() {
                            all.extend(self.lines_of(ctx, model, *id, name, env)?);
                        }
                        let with = Some((field.comodel.clone(), all));
                        let before = self.0.written_with.replace(with);
                        let done = ops::call_method(ctx, &lines(vec![*line]), "write", values);
                        self.0.written_with.replace(before);
                        done?;
                    }
                    [Value::Int(2), Value::Int(line), ..] => waiting.delete.push(*line),
                    [Value::Int(3), Value::Int(line), ..] => unlink(&mut waiting, vec![*line])?,
                    [Value::Int(4), Value::Int(line), ..] => {
                        waiting.link(last, &[*line]);
                        may_clear = false;
                    }
                    [Value::Int(code @ (5 | 6)), rest @ ..] => {
                        let set = match (code, rest) {
                            (6, [_, Value::Int(line), ..]) => vec![*line],
                            (6, [_, set, ..]) => ids_in(set)?,
                            _ => Vec::new(),
                        };
                        if !may_clear {
                            if !set.is_empty() {
                                waiting.link(last, &set);
                            }
                            continue;
                        }
                        flush(std::mem::take(&mut waiting))?;
                        let mut gone = Vec::new();
                        for id in ids.iter() {
                            gone.extend(self.lines_of(ctx, model, *id, name, env)?);
                        }
                        gone.retain(|line| !set.contains(line));
                        unlink(&mut waiting, gone)?;
                        let to = Value::records(model, vec![last], Rc::clone(env));
                        ops::setattr(ctx, &lines(set), inverse, to)?;
                    }
                    _ => {
                        return Err(Exc::not_lowered(format!(
                            "the command {command:?} for {model}.{name}"
                        )))
                    }
                }
            }
        }
        flush(waiting)
    }

    /// What a method sees of the records that a field has: of several none that is
    /// archived, unless the context of the field or that of the record says so.
    fn active(
        &self,
        ctx: &Ctx,
        model: &str,
        name: &str,
        of: &Records,
        env: &Rc<Env>,
    ) -> R<Vec<i64>> {
        let all = of.ids.to_vec();
        let archived = self.0.registry.attribute(&of.model, "_active_name");
        let archived = archived.filter(|archived| !archived.is_empty());
        let field = self.0.registry.field(model, name);
        let field = field.filter(|f| matches!(&*f.kind, "one2many" | "many2many"));
        let (Some(archived), Some(field)) = (archived, field) else {
            return Ok(all);
        };
        let own = field.own.get("context").and_then(|c| c.get("active_test"));
        let sees_all = match own {
            Some(own) => own.as_bool() == Some(false),
            None => {
                let given = env.context.get(&Value::str("active_test"));
                given.is_some_and(|given| !given.truthy())
            }
        };
        if sees_all {
            return Ok(all);
        }
        // Odoo has the database look.
        let _asked = self.live().map(Live::asking);
        let mut seen = Vec::with_capacity(all.len());
        for id in all {
            if self.read(ctx, &of.model, id, archived, env)?.truthy() {
                seen.push(id);
            }
        }
        Ok(seen)
    }

    /// The ids in a one2many of a record.
    fn lines_of(&self, ctx: &Ctx, model: &str, id: i64, name: &str, env: &Rc<Env>) -> R<Vec<i64>> {
        match self.read(ctx, model, id, name, env)? {
            Value::Records(lines) => Ok(lines.ids.to_vec()),
            _ => Err(Exc::type_error(format!("{model}.{name} is of records"))),
        }
    }

    /// `records.copy_data(default)`: the values to create a copy of each with.
    fn copy_data(&self, ctx: &Ctx, records: &Records, default: Option<&Value>) -> R {
        let mut own = Dict::default();
        if let Some(default) = default.filter(|d| d.truthy()) {
            ops::update(&mut own, default)?;
        }
        let fields: Vec<(&str, &Field)> = self
            .0
            .registry
            .fields(&records.model)
            .filter(|(name, field)| {
                // One that is only a form's has no value to take over.
                let kept = field.stored || !field.compute.is_empty() || !field.related.is_empty();
                let given = own.get(&Value::str(*name)).is_some();
                field.copied && kept && !given && !OWN.contains(name)
            })
            .collect();
        let mut all = Vec::new();
        for id in records.ids.iter() {
            let one = single(&records.model, *id, &records.env);
            let mut values = own.clone();
            for (name, field) in &fields {
                let value = ops::getitem(ctx, &one, &Value::str(*name))?;
                let value = match (field.kind.as_str(), &value) {
                    ("one2many", Value::Records(r)) => {
                        let mut ids = r.ids.to_vec();
                        ids.sort_unstable();
                        let lines = Value::records(&r.model, ids, Rc::clone(&r.env));
                        let lines = ops::call_method(ctx, &lines, "copy_data", Args::new())?;
                        let lines = iter(&lines)?.collect()?.into_iter();
                        let create = |line| Value::tuple(vec![Value::Int(0), Value::Int(0), line]);
                        Value::list(lines.map(create).collect())
                    }
                    _ => to_write(field, &value),
                };
                values.insert(Value::str(*name), value)?;
            }
            all.push(Value::dict(values));
        }
        Ok(Value::list(all))
    }

    /// The fields of other records that lead to deleted ones and become empty.
    /// It is an error when a foreign key of the database says anything else.
    fn left(&self, model: &str, gone: &[i64]) -> R<Vec<Place>> {
        let mut empty = Vec::new();
        for (from, rows) in self.0.rows.borrow().iter() {
            for (name, field) in self.0.registry.fields(from) {
                if field.ondelete.is_empty() || field.comodel != model {
                    continue;
                }
                for (id, row) in rows.iter().filter(|(_, row)| row.present) {
                    let leads = matches!(row.slot(name), Some(Slot { value: Value::Records(r), .. })
                        if r.ids.iter().any(|id| gone.contains(id)));
                    if !leads || (from == model && gone.contains(&id)) {
                        continue;
                    }
                    if field.ondelete != "set null" {
                        return Err(Exc::not_lowered(format!(
                            "deleting what {from}({id}).{name} leads to"
                        )));
                    }
                    empty.push((from.to_owned(), id, name.to_owned()));
                }
            }
        }
        Ok(empty)
    }

    /// `env.execute_query(sql)`, or `env.execute_query_dict(sql)`.
    fn answer_query(&self, ctx: &Ctx, sql: &Value, named: bool, env: &Rc<Env>) -> R {
        // What it reads is written first.
        let mut reads: BTreeMap<Rc<str>, Vec<Rc<str>>> = BTreeMap::new();
        for field in iter(&ops::attr(ctx, sql, "to_flush")?)?.collect()? {
            let Value::Field(field) = field else {
                return Err(Exc::type_error("SQL reads fields"));
            };
            reads
                .entry(Rc::clone(&field.0))
                .or_default()
                .push(Rc::clone(&field.1));
        }
        for (model, names) in reads {
            self.flush_fields(ctx, &model, &names, env)?;
        }
        let sql = Sql::of(ctx, sql)?;
        let found = self.with_live(|live| self.execute(live, &sql.code, &sql.params))?;
        let mut out = Vec::new();
        for row in found.rows {
            if named {
                out.push(by_column(&found.names, &row)?);
                continue;
            }
            let cells = row.iter().map(Column::value);
            out.push(Value::tuple(cells.collect::<R<Vec<_>>>()?));
        }
        Ok(Value::list(out))
    }

    fn with_live<T>(&self, ask: impl FnOnce(&Live) -> R<T>) -> R<T> {
        let live = self.live();
        ask(live.ok_or_else(|| Exc::not_lowered("a database"))?)
    }

    /// `with env.cr.savepoint(flush=...) as savepoint`. Only a flushing one
    /// forgets what the store knows when it is rolled back.
    fn savepoint(&self, flush: bool) -> Value {
        let store = self.clone();
        context::manager(move |ctx| {
            if flush {
                store.flush_cursor(ctx, &store.env())?;
            }
            if let Some(joint) = &mut *store.0.joint.borrow_mut() {
                joint.before.push(joint.changed.clone());
            }
            store.with_live(|live| {
                live.run("SAVEPOINT od_orm")?;
                live.savepoints.set(live.savepoints.get() + 1);
                Ok(())
            })?;
            let kind = if flush { FLUSHING } else { PLAIN };
            Ok(context::Entered {
                value: single(SAVEPOINT, kind, &store.env()),
                exit: Box::new(move |ctx, thrown| {
                    let end = || {
                        let written = if flush && thrown.is_none() {
                            store.flush_cursor(ctx, &store.env())
                        } else {
                            Ok(())
                        };
                        if thrown.is_some() || written.is_err() {
                            store.roll_back(ctx, flush)?;
                        }
                        store.with_live(|live| live.control("RELEASE SAVEPOINT od_orm"))?;
                        written.map(|()| false)
                    };
                    // It is open until then: what is written may commit.
                    let ended = end();
                    if let Some(joint) = &mut *store.0.joint.borrow_mut() {
                        joint.before.pop();
                    }
                    store.with_live(|live| {
                        live.savepoints.set(live.savepoints.get() - 1);
                        Ok(())
                    })?;
                    ended
                }),
            })
        })
    }

    /// Back to the last savepoint, as often as somebody likes.
    fn roll_back(&self, ctx: &Ctx, flush: bool) -> R<()> {
        self.with_live(|live| live.control("ROLLBACK TO SAVEPOINT od_orm"))?;
        if flush {
            self.forget_all();
            // What was to be done before the changes are kept goes with them.
            if let Some(waiting) = self.0.precommit.get() {
                ops::call_method(ctx, waiting, "clear", Args::new())?;
            }
        }
        Ok(())
    }

    /// What was read for an answer before this one is not known: each answer to a browser
    /// is a transaction of its own in Odoo. Nothing may be waiting to be written.
    pub fn begin_request(&self) {
        self.forget_all();
    }

    /// Forget everything, also what is still to be computed.
    fn forget_all(&self) {
        self.0.rows.borrow_mut().clear();
        if let Some(Value::Dict(cache)) = self.0.cache.get() {
            cache.borrow_mut().map.clear();
        }
        if let Some(live) = self.live() {
            live.forget();
        }
        self.0.deferred.borrow_mut().clear();
        if let Some(joint) = &mut *self.0.joint.borrow_mut() {
            let Joint {
                model,
                changed,
                before,
                given,
                ..
            } = joint;
            let before = before.last();
            if let Some(given) = given {
                changed.retain_mut(|(place, ids)| {
                    if *model == place.0 && given.contains(&place.1) {
                        return true;
                    }
                    let known = before.and_then(|all| all.iter().find(|(known, _)| known == place));
                    known.is_some_and(|(_, known)| {
                        ids.clone_from(known);
                        true
                    })
                });
            }
        }
    }

    /// What `env.cr` does when there is a database.
    fn statement(&self, ctx: &Ctx, live: &Live, name: &str, args: &Args) -> R {
        let row = |row: Vec<crate::database::Cell>| -> R {
            Ok(Value::tuple(
                row.iter().map(|c| c.value()).collect::<R<_>>()?,
            ))
        };
        match (name, &*args.pos) {
            ("execute", [sql @ Value::Instance(_)]) => {
                let sql = Sql::of(ctx, sql)?;
                let rows = self.execute(live, &sql.code, &sql.params)?;
                live.fetched.replace((rows.names, rows.rows.into()));
                Ok(Value::None)
            }
            ("execute", [Value::Str(sql), parameters @ ..]) if parameters.len() < 2 => {
                let none = Value::None;
                let rows = self.execute(live, sql, parameters.first().unwrap_or(&none))?;
                live.fetched.replace((rows.names, rows.rows.into()));
                Ok(Value::None)
            }
            ("execute_values", [Value::Str(sql), rows]) => {
                let all = iter(rows)?.collect()?;
                if all.is_empty() {
                    live.fetched.replace(Default::default());
                    return Ok(Value::None);
                }
                let all = all.iter().map(crate::database::literal);
                let all = all.collect::<R<Vec<_>>>()?.join(", ");
                let rows = live.run(&sql.replacen("%s", &all, 1))?;
                live.fetched.replace((rows.names, rows.rows.into()));
                Ok(Value::None)
            }
            ("fetchone", []) => {
                let next = live.fetched.borrow_mut().1.pop_front();
                next.map_or(Ok(Value::None), row)
            }
            ("fetchall", []) => {
                let all = live.fetched.take().1.into_iter().map(row);
                Ok(Value::list(all.collect::<R<_>>()?))
            }
            ("dictfetchall", []) => {
                let (names, rows) = live.fetched.take();
                let all = rows.iter().map(|row| by_column(&names, row));
                Ok(Value::list(all.collect::<R<_>>()?))
            }
            // When the transaction began.
            ("now", []) => {
                let rows = live.run("SELECT (now() AT TIME ZONE 'UTC')::text")?;
                match rows.rows.first().and_then(|row| row.first()) {
                    Some(Column::Text(now)) => Ok(Value::DateTime(Rc::new(DateTime::parse(now)?))),
                    other => Err(Exc::type_error(format!("the time {other:?}"))),
                }
            }
            ("savepoint", []) => {
                let flush = by_name(args, "flush").is_none_or(Value::truthy);
                Ok(self.savepoint(flush))
            }
            // The transaction is the caller's, who keeps or drops all of it. What
            // is said to be kept before that is kept from a later rollback.
            // One within a savepoint ends that, and in Odoo the end of the `with`
            // finds it gone. Here it would take with it what is kept.
            ("commit", []) if live.savepoints.get() > 0 => {
                Err(Exc::not_lowered("env.cr.commit() within a savepoint"))
            }
            ("commit", []) => {
                self.commit(ctx, &self.env())?;
                live.control("SAVEPOINT od_kept")?;
                live.kept_some.set(true);
                Ok(Value::None)
            }
            ("rollback", []) if live.kept_some.get() => {
                live.control("ROLLBACK TO SAVEPOINT od_kept")?;
                self.forget_all();
                // What was to be done before the changes are kept goes with them.
                if let Some(waiting) = self.0.precommit.get() {
                    ops::call_method(ctx, waiting, "clear", Args::new())?;
                }
                Ok(Value::None)
            }
            _ => Err(Exc::not_lowered(format!("env.cr.{name}()"))),
        }
    }

    fn cursor(&self, ctx: &Ctx, name: &str, args: &Args) -> R {
        match self.live() {
            Some(live) => self.statement(ctx, live, name, args),
            None => Err(Exc::not_lowered(format!(
                "env.cr.{name}() without a database"
            ))),
        }
    }
}

#[cfg(test)]
mod held {
    use super::{Held, Place};
    use std::collections::HashSet;
    use std::rc::Rc;

    fn place(name: &str) -> Place {
        ("doc".to_owned(), 2, name.to_owned())
    }

    fn set(names: &[&str]) -> Rc<HashSet<Place>> {
        Rc::new(names.iter().map(|name| place(name)).collect())
    }

    /// A field stays as it is when every change held it, whether as the field
    /// or as the method that computes it, and not when one of them did not.
    #[test]
    fn every_change_has_to_hold_a_field_under_either_name() {
        let (field, method) = (place("total"), place("_total"));
        assert!(!Held::default().holds(&field, &method));
        let mut held = Held::default().after(&set(&["total"]));
        assert!(held.holds(&field, &method));
        held.and(Held::default().after(&set(&["_total"])));
        assert!(held.holds(&field, &method));
        held.and(Held::default().after(&set(&["other"])));
        assert!(!held.holds(&field, &method));
        // The same again adds nothing.
        let sets = held.0.len();
        held.and(Held::default().after(&set(&["other"])));
        assert_eq!(held.0.len(), sets);
    }

    /// What was held at an earlier step is held at every later one.
    #[test]
    fn what_an_earlier_step_held_is_held_after_it() {
        let (field, method) = (place("grand"), place("_grand"));
        let first = Held::default().after(&set(&["grand"]));
        assert!(first.after(&set(&[])).holds(&field, &method));
        assert!(!Held::default().after(&set(&[])).holds(&field, &method));
    }

    /// A set with more in it than one that is there says nothing more, and one
    /// with less takes its place, whichever comes first.
    #[test]
    fn only_the_smallest_sets_are_kept() {
        let of = |names: &[&str]| Held::default().after(&set(names));
        let (few, more, other) = (&["a"][..], &["a", "b"][..], &["b", "c"][..]);
        for order in [[few, more, other], [more, other, few], [other, more, few]] {
            let mut held = Held::default();
            for names in order {
                held.and(of(names));
            }
            assert_eq!(held.0.len(), 2, "{order:?}");
            assert!(held.0.contains(&set(few)) && held.0.contains(&set(other)));
            // What no order may change: "a" and "b" are held by both, "a" is not.
            assert!(held.holds(&place("a"), &place("b")));
            assert!(!held.holds(&place("a"), &place("a")));
        }
        // The same when a step on the way adds what is held.
        let mut both = of(few);
        both.and(of(other));
        assert_eq!(both.after(&set(&["a", "b", "c"])).0.len(), 1);
    }
}
