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

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::rc::Rc;

use ruff_python_polyfill::{
    builtins, func, iter, ops, Args, Ctx, Date, Dict, Env, Exc, FieldType, Host, Records, Value, R,
};

use crate::registry::{Field, Registry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Current,
    /// Computed, and something it depends on changed since.
    Stale,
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
}

const ZERO: Value = Value::Int(0);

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
        }
    }

    fn null() -> Self {
        Self {
            value: ZERO,
            present: false,
            state: State::Current,
            loaded: false,
        }
    }

    fn clear(&mut self) {
        *self = Self {
            state: State::Cleared,
            ..Self::null()
        };
    }

    fn stale(&self) -> bool {
        self.state == State::Stale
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
    slots: BTreeMap<String, Slot>,
    /// Created here, so a field without a value is empty, not unknown.
    created: bool,
}

impl Row {
    fn new() -> Self {
        Self {
            present: true,
            created: true,
            ..Self::default()
        }
    }

    /// The slot of a field of which something is known.
    fn slot(&self, field: &str) -> Option<&Slot> {
        self.slots
            .get(field)
            .filter(|slot| self.present && slot.state != State::Cleared)
    }

    /// Delete the record. Its position stays.
    fn clear(&mut self) {
        self.present = false;
        self.slots.values_mut().for_each(Slot::clear);
    }
}

type Rows = BTreeMap<String, BTreeMap<i64, Row>>;
/// A field of a record.
type Place = (String, i64, String);
/// Answers a method the slice leaves to its host.
pub type Answer = fn(&Store, &Ctx, &Records, Args) -> R;
/// Answers an SQL query that contains a text: the store, the parameters.
pub type Query = fn(&Store, &Ctx, &Value) -> R<Vec<Value>>;

#[derive(Default)]
struct Inner {
    registry: Registry,
    rows: RefCell<Rows>,
    next_id: Cell<i64>,
    /// `(model, id, compute method)` running now.
    computing: RefCell<HashSet<Place>>,
    /// Fields whose value the running write gives, which no change recomputes.
    protected: RefCell<HashSet<Place>>,
    answers: BTreeMap<&'static str, Answer>,
    queries: Vec<(&'static str, Query)>,
    complete: Option<BTreeSet<(String, String)>>,
    fetched: RefCell<Vec<Value>>,
    notes: RefCell<BTreeMap<(&'static str, i64), Value>>,
    today: Option<Date>,
    company: i64,
    user: i64,
    /// `odoo.tools.float_round`.
    float_round: Option<fn(&Ctx, Args) -> R>,
}

/// The records and the registry they follow. A clone is another handle.
#[derive(Clone)]
pub struct Store(Rc<Inner>);

/// What a [`Store`] needs besides the registry.
#[derive(Default)]
pub struct Setup {
    pub registry: Registry,
    /// The company of an environment that names none.
    pub company: i64,
    /// Whose environment it is; 0 for Odoo's own user.
    pub user: i64,
    pub today: Option<Date>,
    pub float_round: Option<fn(&Ctx, Args) -> R>,
    /// By method name, or by `model.method`, which wins.
    pub answers: BTreeMap<&'static str, Answer>,
    pub queries: Vec<(&'static str, Query)>,
    /// The one2many fields, by model and name, whose records are all loaded
    /// with it, and `search` for each model that can be searched. Reading
    /// another list is an error. `None`: all are complete.
    pub complete: Option<BTreeSet<(String, String)>>,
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

fn single(model: &str, id: i64, env: &Rc<Env>) -> Value {
    Value::records(model, vec![id], Rc::clone(env))
}

impl Store {
    pub fn new(setup: Setup) -> Self {
        Self(Rc::new(Inner {
            registry: setup.registry,
            next_id: Cell::new(1),
            answers: setup.answers,
            queries: setup.queries,
            complete: setup.complete,
            today: setup.today,
            company: setup.company,
            user: if setup.user == 0 { 1 } else { setup.user },
            float_round: setup.float_round,
            ..Inner::default()
        }))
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
        let row = rows
            .entry(model.to_owned())
            .or_default()
            .entry(id)
            .or_default();
        row.present = true;
        row.slots.insert(
            field.to_owned(),
            Slot {
                loaded: true,
                ..slot
            },
        );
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
        rows.get(model)
            .into_iter()
            .flatten()
            .filter(|(_, row)| row.present)
            .map(|(id, _)| *id)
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
        let of = rows.iter().find(|(_, rows)| rows.contains_key(&id));
        of.map(|(model, _)| model.clone())
    }

    /// Keep something about a record that is no field, for the host's answers.
    pub fn note(&self, what: &'static str, id: i64, value: Value) {
        self.0.notes.borrow_mut().insert((what, id), value);
    }

    pub fn noted(&self, what: &'static str, id: i64) -> Option<Value> {
        self.0.notes.borrow().get(&(what, id)).cloned()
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
            rows.range_mut(..0).for_each(|(_, row)| row.clear());
        }
    }

    fn slot(&self, model: &str, id: i64, field: &str) -> Option<Slot> {
        self.0
            .rows
            .borrow()
            .get(model)?
            .get(&id)?
            .slot(field)
            .cloned()
    }

    fn put(&self, model: &str, id: i64, field: &str, value: Value) {
        let known = self.0.registry.field(model, field);
        self.put_slot(model, id, field, Slot::of(known, value));
    }

    fn put_slot(&self, model: &str, id: i64, field: &str, slot: Slot) {
        if let Some(row) = self
            .0
            .rows
            .borrow_mut()
            .get_mut(model)
            .and_then(|rows| rows.get_mut(&id))
            .filter(|row| row.present)
        {
            row.slots.insert(field.to_owned(), slot);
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
        if let Some(method) = ctx.method(model, method) {
            return (method.f)(ctx, Args::new().pos(single(model, id, env)));
        }
        let own = format!("{model}.{method}");
        let answer = self.0.answers.get(own.as_str());
        let answer = answer.ok_or_else(|| Exc::not_lowered(own.as_str()))?;
        let record = Records {
            model: model.into(),
            ids: vec![id].into(),
            env: Rc::clone(env),
        };
        answer(self, ctx, &record, Args::new())
    }

    /// Run what `@api.constrains` checks after a change of these fields.
    pub fn validate(&self, ctx: &Ctx, model: &str, id: i64, names: &[&str]) -> R<()> {
        // Records that are not stored are not checked.
        if id > 0 {
            for check in self.0.registry.checks(model, names) {
                self.run(ctx, model, id, check, &Rc::new(Env::default()))?;
            }
        }
        Ok(())
    }

    fn can_compute(&self, ctx: &Ctx, model: &str, method: &str) -> bool {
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
        let Some(created) = self
            .0
            .rows
            .borrow()
            .get(model)
            .and_then(|rows| rows.get(&id))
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
        let slot = self.slot(model, id, name);
        let place = |what: &str| (model.to_owned(), id, what.to_owned());
        let running =
            !field.compute.is_empty() && self.0.computing.borrow().contains(&place(&field.compute));
        match slot {
            Some(slot)
                if !slot.stale() || running || self.0.protected.borrow().contains(&place(name)) =>
            {
                return Ok(slot.shown(field, env));
            }
            None if running => return Ok(Self::empty(field, env)),
            _ => {}
        }
        if let Some((last, relations)) = field.related.split_last() {
            let mut at = single(model, id, env);
            // `related` follows the first record of each relation.
            let first = |of: &Value| ops::slice(of, &Value::None, &Value::Int(1));
            for part in relations {
                at = ops::getitem(ctx, &first(&at)?, &Value::str(part.as_str()))?;
                // Nothing at the end of an empty relation, whatever its model.
                if !at.truthy() {
                    return Ok(Self::empty(field, env));
                }
            }
            return ops::getitem(ctx, &first(&at)?, &Value::str(last.as_str()));
        }
        // One that Odoo computes for a new record is read like any other later.
        let kept = !created && field.stored && slot.is_none();
        if field.kind == "one2many" && (field.compute.is_empty() || kept) {
            let known = self.0.complete.as_ref();
            if !created && known.is_some_and(|k| !k.contains(&(model.to_owned(), name.to_owned())))
            {
                return Err(Exc::not_lowered(format!(
                    "not all {name} of {model}({id}) are loaded"
                )));
            }
            let mut lines = Vec::new();
            for line in self.lines(field, id) {
                if self.in_domain(ctx, field, line, env)? {
                    lines.push(line);
                }
            }
            let lines = Value::records(&field.comodel, lines, Rc::clone(env));
            return match &lines {
                // They are read in the order of their model.
                Value::Records(r) if !created && r.ids.len() > 1 => {
                    let ids = self.ordered(ctx, &field.comodel, r)?;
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
        let given = match &field.default {
            None => Some(Self::empty(field, env)),
            Some(Ok(value)) => {
                Some(self.convert_field(ctx, field, &single(model, id, env), &constant(value)?)?)
            }
            Some(Err(())) => None,
        };
        if let (true, Some(value)) = (created, given) {
            return Ok(value);
        }
        Err(Exc::not_lowered(if created {
            format!("the default of {model}.{name} was not given")
        } else {
            format!("{model}({id}).{name} is not loaded")
        }))
    }

    /// The records of a one2many: those whose many2one is this one, by id.
    fn lines(&self, field: &Field, id: i64) -> Vec<i64> {
        let rows = self.0.rows.borrow();
        let leads_here = |row: &Row| match row.slot(&field.inverse_name) {
            Some(Slot {
                value: Value::Records(r),
                ..
            }) => r.ids.first() == Some(&id),
            _ => false,
        };
        let lines = rows.get(&field.comodel).into_iter().flatten();
        lines
            .filter(|(_, row)| leads_here(row))
            .map(|(id, _)| *id)
            .collect()
    }

    fn in_domain(&self, ctx: &Ctx, field: &Field, line: i64, env: &Rc<Env>) -> R<bool> {
        match &field.domain {
            None => Ok(true),
            Some(Err(domain)) => Err(Exc::not_lowered(format!("the one2many domain {domain}"))),
            Some(Ok(leaves)) => {
                for (name, accepted) in leaves {
                    let value = self.read(ctx, &field.comodel, line, name, env)?;
                    let accepted = accepted.iter().map(constant).collect::<R<Vec<_>>>()?;
                    if !accepted.iter().any(|a| a.py_eq(&value)) {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
        }
    }

    fn compute(&self, ctx: &Ctx, model: &str, id: i64, name: &str, env: &Rc<Env>) -> R {
        let field = self.known(model, name)?;
        if !self.can_compute(ctx, model, &field.compute) {
            return Err(Exc::not_lowered(format!(
                "{model}.{name} is computed by {}",
                field.compute
            )));
        }
        let place = (model.to_owned(), id, field.compute.clone());
        // Everything the method computes is current once it ran.
        let group: Vec<String> = self
            .0
            .registry
            .computed_by(model, &field.compute)
            .map(|(n, _)| n.to_owned())
            .collect();
        self.0.computing.borrow_mut().insert(place.clone());
        let done = self.run(ctx, model, id, &field.compute, env);
        self.0.computing.borrow_mut().remove(&place);
        done?;
        for other in &group {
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
                            Some(f) => Slot::of(Some(f), Self::empty(f, env)),
                            None => Slot::null(),
                        }
                    })
                };
                self.put_slot(model, id, other, kept);
            }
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
        if field.stored {
            let group: Vec<&str> = group.iter().map(String::as_str).collect();
            self.validate(ctx, model, id, &group)?;
        }
        Ok(slot.shown(field, env))
    }

    fn forget(&self, model: &str, id: i64, field: &str) {
        let mut rows = self.0.rows.borrow_mut();
        let row = rows.get_mut(model).and_then(|rows| rows.get_mut(&id));
        if let Some(slot) = row.and_then(|row| row.slots.get_mut(field)) {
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

    /// Mark everything that depends on a field of a record, through fields that
    /// have no value or are held as they are too.
    pub fn changed(&self, model: &str, id: i64, name: &str) {
        let mut seen = HashSet::new();
        let mut queue = vec![(model.to_owned(), id, name.to_owned())];
        while let Some((model, id, name)) = queue.pop() {
            for dependent in self.0.registry.dependents(&model, &name) {
                let Some(field) = self.0.registry.field(&dependent.model, &dependent.field) else {
                    continue;
                };
                // Without a path the record itself depends on its field.
                let others = if dependent.path.is_empty() {
                    vec![id]
                } else {
                    self.all_ids(&dependent.model)
                };
                for other in others {
                    let place = (dependent.model.clone(), other, dependent.field.clone());
                    let running = (place.0.clone(), other, field.compute.clone());
                    if seen.contains(&place)
                        || !self.walk(&place.0, other, &dependent.path).1.contains(&id)
                    {
                        continue;
                    }
                    if !self.0.protected.borrow().contains(&place)
                        && !self.0.computing.borrow().contains(&running)
                    {
                        self.add_to_compute(&place.0, other, &place.2);
                    }
                    seen.insert(place.clone());
                    queue.push(place);
                }
            }
        }
    }

    /// `env.add_to_compute(field, record)`: compute it again, and nothing that
    /// depends on it unless it changes.
    pub fn add_to_compute(&self, model: &str, id: i64, field: &str) {
        let mut rows = self.0.rows.borrow_mut();
        let row = rows.get_mut(model).and_then(|rows| rows.get_mut(&id));
        if let Some(slot) = row.and_then(|row| row.slots.get_mut(field)) {
            if slot.state == State::Current {
                slot.state = State::Stale;
            }
        }
    }

    // ── writing ───────────────────────────────────────────────────────────

    /// A value as the field keeps it.
    pub fn convert(&self, ctx: &Ctx, record: &Value, name: &str, value: &Value) -> R {
        let Value::Records(r) = record else {
            return Err(Exc::type_error("convert() takes a record"));
        };
        self.convert_field(ctx, self.known(&r.model, name)?, record, value)
    }

    /// The record gives the currency and may be of another model than the
    /// field: a move for the amounts of its future lines.
    fn convert_field(&self, ctx: &Ctx, field: &Field, record: &Value, value: &Value) -> R {
        let Value::Records(r) = record else {
            return Err(Exc::type_error("convert() takes a record"));
        };
        let name = field.name.as_str();
        let number = |value: &Value| {
            let value = if value.truthy() {
                value.clone()
            } else {
                Value::Int(0)
            };
            builtins::call(ctx, "float", Args::new().pos(value))
        };
        let relation = |ids| Value::records(&field.comodel, ids, Rc::clone(&r.env));
        Ok(match (field.kind.as_str(), value) {
            ("monetary", v) => {
                let amount = number(v)?;
                let currency =
                    ops::getitem(ctx, record, &Value::str(field.currency_field.as_str()))?;
                if amount.truthy() && currency.truthy() {
                    ops::call_method(ctx, &currency, "round", Args::new().pos(amount))?
                } else {
                    amount
                }
            }
            ("float", v) => match (field.digits, self.0.float_round) {
                (None, _) => number(v)?,
                (Some(digits), Some(round)) => round(
                    ctx,
                    Args::new()
                        .pos(number(v)?)
                        .kw("precision_digits", Value::Int(digits)),
                )?,
                _ => {
                    return Err(Exc::not_lowered(format!(
                        "the digits of {}.{name}",
                        r.model
                    )))
                }
            },
            ("integer", v) if v.truthy() => builtins::call(ctx, "int", Args::new().pos(v.clone()))?,
            ("integer", _) => Value::Int(0),
            ("boolean", v) => Value::Bool(v.truthy()),
            ("many2one", Value::Int(id)) => relation(vec![*id]),
            ("many2one" | "many2many", Value::Records(v)) if *v.model == *field.comodel => {
                relation(v.ids.to_vec())
            }
            ("many2one" | "many2many", v) if !v.truthy() => relation(Vec::new()),
            ("many2many", Value::List(commands)) => {
                let mut ids = Vec::new();
                if let [id] = &*r.ids {
                    if let Some(Slot {
                        value: Value::Records(now),
                        ..
                    }) = self.slot(&r.model, *id, name)
                    {
                        ids = now.ids.to_vec();
                    }
                }
                for command in commands.borrow().iter() {
                    apply(&mut ids, command)?;
                }
                relation(ids)
            }
            ("date", Value::Str(s)) => Value::Date(Date::parse(s)?),
            ("binary", Value::None) => Value::Bool(false),
            ("binary", v) => v.clone(),
            ("date" | "char" | "text" | "html" | "selection" | "json" | "properties", v)
                if !v.truthy() =>
            {
                // An empty string stays one.
                if matches!(v, Value::Str(_)) {
                    v.clone()
                } else {
                    Value::Bool(false)
                }
            }
            ("date", v @ Value::Date(_))
            | ("char" | "text" | "html" | "selection", v @ Value::Str(_))
            | ("json", v @ (Value::Dict(_) | Value::FrozenDict(_))) => v.clone(),
            (kind, v) => {
                return Err(Exc::not_lowered(format!(
                    "a '{}' for {}.{name}, a {kind}",
                    v.type_name(),
                    r.model
                )));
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
        let field = self.known(model, name)?;
        let record = single(model, id, env);
        let value = self.convert(ctx, &record, name, value)?;
        if !field.related.is_empty() {
            let now = self.read(ctx, model, id, name, env)?;
            if now.py_eq(&value) {
                return Ok(());
            }
            return Err(Exc::not_lowered(format!(
                "writing through the related field {model}.{name}"
            )));
        }
        let before = self.slot(model, id, name);
        // An amount that only needs rounding to be the new one is kept as it is.
        if let (Some(slot), "monetary") = (&before, field.kind.as_str()) {
            if slot.value.truthy()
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
        let slot = Slot::of(Some(field), value);
        // NULL is no zero: one that replaces the other is a change.
        let same = before.is_some_and(|s| {
            s.present == slot.present
                && s.value.py_eq(&slot.value)
                && s.value.type_name() == slot.value.type_name()
        });
        self.put_slot(model, id, name, slot);
        // What a method computes was marked with its dependents when that on
        // which it depends changed.
        let computed =
            self.0
                .computing
                .borrow()
                .contains(&(model.to_owned(), id, field.compute.clone()));
        if !same && !computed {
            self.changed(model, id, name);
            for (owner, lines) in self.0.registry.backwards(model, name) {
                for id in &owners {
                    self.changed(owner, *id, lines);
                }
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
        for name in names {
            let Some(field) = self
                .0
                .registry
                .field(model, name)
                .filter(|f| !f.compute.is_empty())
            else {
                continue;
            };
            for (other, _) in self.0.registry.computed_by(model, &field.compute) {
                let place = (model.to_owned(), id, other.to_owned());
                if self.0.protected.borrow_mut().insert(place.clone()) {
                    held.push(place);
                }
            }
        }
        held
    }

    /// `record.write(values)`: the values, then the inverse of each field that
    /// has one.
    pub fn write(&self, ctx: &Ctx, model: &str, id: i64, values: &Value, env: &Rc<Env>) -> R<()> {
        let names = self.set(ctx, model, id, values, env)?;
        let names: Vec<&str> = names.iter().map(|n| &**n).collect();
        self.validate(ctx, model, id, &names)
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
                .try_for_each(|name| self.inverse(ctx, model, id, name, env))
        })?;
        Ok(names)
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
        let names: Vec<Rc<str>> = pairs.iter().map(|(n, _)| Rc::clone(n)).collect();
        self.protecting(model, &[id], &names, || {
            for (name, value) in &pairs {
                self.assign(ctx, model, id, name, value, env)?;
            }
            // Written is changed, also when the value is the same, and so is the
            // list on the other side of a many2one.
            for name in &names {
                self.changed(model, id, name);
                let slot = self.slot(model, id, name);
                if let Some(Value::Records(r)) = slot.map(|s| s.value) {
                    for (owner, lines) in self.0.registry.backwards(model, name) {
                        r.ids.iter().for_each(|id| self.changed(owner, *id, lines));
                    }
                }
            }
            Ok(())
        })?;
        Ok(given)
    }

    /// Protect of each new record what it was given while `body` runs.
    fn protecting_each(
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

    /// Run the inverse method of a field that a record was given, if it has one.
    fn inverse(&self, ctx: &Ctx, model: &str, id: i64, name: &str, env: &Rc<Env>) -> R<()> {
        let inverse = &self.known(model, name)?.inverse;
        if inverse.is_empty() {
            return Ok(());
        }
        let record = Records {
            model: model.into(),
            ids: vec![id].into(),
            env: Rc::clone(env),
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
        self.validate_new(ctx, model, id, &names)?;
        Ok(id)
    }

    /// Check a new record: what it was given, what it has by default, and what
    /// is computed before it is stored.
    pub fn validate_new(&self, ctx: &Ctx, model: &str, id: i64, given: &[Rc<str>]) -> R<()> {
        let fields = self.0.registry.fields(model);
        let had = fields.filter(|(_, f)| f.precompute || f.default.is_some());
        let names: Vec<&str> = had
            .map(|(name, _)| name)
            .chain(given.iter().map(|n| &**n))
            .collect();
        self.validate(ctx, model, id, &names)
    }

    /// A new record that already has its values: what is not loaded into it is
    /// computed or empty.
    pub fn begin(&self, model: &str) -> i64 {
        let id = self.0.next_id.get();
        self.0.next_id.set(id + 1);
        self.0
            .rows
            .borrow_mut()
            .entry(model.to_owned())
            .or_default()
            .insert(id, Row::new());
        id
    }

    fn unlink(&self, model: &str, id: i64) {
        let mut led = Vec::new();
        if let Some(row) = self
            .0
            .rows
            .borrow_mut()
            .get_mut(model)
            .and_then(|rows| rows.get_mut(&id))
        {
            for (name, slot) in &row.slots {
                if let Value::Records(r) = &slot.value {
                    led.push((name.clone(), Rc::clone(r)));
                }
            }
            row.clear();
        }
        for (name, r) in led {
            for (owner, lines) in self.0.registry.backwards(model, &name) {
                r.ids.iter().for_each(|id| self.changed(owner, *id, lines));
            }
        }
    }

    /// Compute what is due: every stored field whose value is stale or, on a new
    /// record, not there yet, as Odoo does before it asks the database. A field
    /// whose method is not compiled stays due.
    fn flush(&self, ctx: &Ctx, only: Option<&str>) -> R<()> {
        // What one method assigns can make due what another computed before.
        loop {
            let due = self.due(ctx, only);
            if due.is_empty() {
                return Ok(());
            }
            for (model, id, name) in due {
                self.read(ctx, &model, id, &name, &Rc::new(Env::default()))?;
            }
        }
    }

    fn due(&self, ctx: &Ctx, only: Option<&str>) -> Vec<Place> {
        let mut due = Vec::new();
        for (model, rows) in self
            .0
            .rows
            .borrow()
            .iter()
            .filter(|(model, _)| only.is_none_or(|only| only == *model))
        {
            for (id, row) in rows.range(1..).filter(|(_, row)| row.present) {
                for (name, field) in self.0.registry.fields(model) {
                    let missing = row.slot(name).map_or(row.created, Slot::stale);
                    // What is held or being computed now is due after that:
                    // to read it here would not change it.
                    let held = |set: &RefCell<HashSet<Place>>, what: &str| {
                        set.borrow()
                            .contains(&(model.clone(), *id, what.to_owned()))
                    };
                    if missing
                        && !(row.slot(name).is_some() && held(&self.0.protected, name))
                        && !held(&self.0.computing, &field.compute)
                        && field.stored
                        && !field.compute.is_empty()
                        && self.can_compute(ctx, model, &field.compute)
                    {
                        due.push((model.clone(), *id, name.to_owned()));
                    }
                }
            }
        }
        due
    }

    /// What the next transaction finds: everything computed, and the records of each
    /// many2many of the model's records in the order of their own model, not in the order they
    /// were given.
    pub fn settle(&self, ctx: &Ctx, model: &str) -> R<()> {
        self.flush(ctx, None)?;
        self.read_again(ctx, model)
    }

    /// Forget what is only in memory.
    fn read_again(&self, ctx: &Ctx, model: &str) -> R<()> {
        // What has no column is computed again when it is needed again.
        for (model, rows) in self.0.rows.borrow_mut().iter_mut() {
            for row in rows.values_mut() {
                for (name, slot) in &mut row.slots {
                    let field = self.0.registry.field(model, name);
                    if !slot.loaded && field.is_some_and(|f| !f.stored && !f.compute.is_empty()) {
                        slot.clear();
                    }
                }
            }
        }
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
                    let ids = self.ordered(ctx, &field.comodel, &r)?;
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
        for (model, rows) in self.0.rows.borrow_mut().iter_mut() {
            for row in rows.values_mut() {
                for (name, slot) in &mut row.slots {
                    let Some(field) = self.0.registry.field(model, name).filter(|f| f.stored)
                    else {
                        continue;
                    };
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
            }
        }
    }

    fn ordered(&self, ctx: &Ctx, model: &str, records: &Records) -> R<Vec<i64>> {
        let order = self
            .0
            .registry
            .order(model)
            .ok_or_else(|| Exc::not_lowered(format!("the order of {model}")))?;
        let mut keyed = Vec::with_capacity(records.ids.len());
        for id in records.ids.iter() {
            let mut key = Vec::with_capacity(order.len());
            for (field, _) in order {
                let value = match field.as_str() {
                    "id" => Value::Int(*id),
                    field => self.read(ctx, model, *id, field, &records.env)?,
                };
                let null = self.is_null(model, *id, field) == Some(true);
                key.push((!null).then_some(value));
            }
            keyed.push((key, *id));
        }
        let mut failed = None;
        keyed.sort_by(|(a, x), (b, y)| {
            for ((p, q), (_, descending)) in a.iter().zip(b).zip(order) {
                // PostgreSQL takes NULL for greater than any value.
                let found = match (p, q) {
                    (Some(p), Some(q)) => ops::compare(p, q),
                    (p, q) => Ok(Some(p.is_none().cmp(&q.is_none()))),
                };
                match found {
                    Ok(Some(Ordering::Equal)) => {}
                    Ok(Some(found)) => return if *descending { found.reverse() } else { found },
                    Ok(None) => {}
                    Err(e) => {
                        failed.get_or_insert(e);
                    }
                }
            }
            x.cmp(y)
        });
        failed.map_or_else(|| Ok(keyed.into_iter().map(|(_, id)| id).collect()), Err)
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

/// One x2many command on a list of ids.
fn apply(ids: &mut Vec<i64>, command: &Value) -> R<()> {
    let parts = iter(command)?.collect()?;
    let refused = || Exc::not_lowered(format!("the relation command {command:?}"));
    match &*parts {
        [Value::Int(3), Value::Int(id), ..] => ids.retain(|i| i != id),
        [Value::Int(4), Value::Int(id), ..] => {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
        [Value::Int(5), ..] => ids.clear(),
        [Value::Int(6), _, new] => {
            ids.clear();
            for id in iter(new)?.collect()? {
                match id {
                    Value::Int(id) if !ids.contains(&id) => ids.push(id),
                    Value::Int(_) => {}
                    _ => return Err(refused()),
                }
            }
        }
        _ => return Err(refused()),
    }
    Ok(())
}

/// Whether a record meets one leaf of a domain, `(field, 'in', values)` or
/// `(field, '=', value)`.
fn holds(ctx: &Ctx, record: &Value, leaf: &Value) -> R<bool> {
    let parts = iter(leaf)?.collect()?;
    let [field @ Value::Str(_), Value::Str(op), wanted] = &*parts else {
        return Err(Exc::not_lowered(format!("the domain leaf {leaf:?}")));
    };
    let value = match ops::getitem(ctx, record, field)? {
        Value::Records(r) if r.ids.len() < 2 => r
            .ids
            .first()
            .map_or(Value::Bool(false), |id| Value::Int(*id)),
        Value::Records(_) => return Err(Exc::not_lowered(format!("the domain leaf {leaf:?}"))),
        value => value,
    };
    match (&**op, wanted) {
        ("in", Value::List(accepted)) => Ok(accepted.borrow().iter().any(|v| v.py_eq(&value))),
        ("=", wanted) => Ok(wanted.py_eq(&value)),
        _ => Err(Exc::not_lowered(format!("the domain leaf {leaf:?}"))),
    }
}

/// The model `env.cr` stands for.
const CURSOR: &str = "odoo.sql_db.Cursor";
/// `env.cache`, likewise.
const CACHE: &str = "odoo.orm.Cache";

impl Host for Store {
    fn field_type(&self, model: &str, name: &str) -> Option<FieldType> {
        self.0.registry.field(model, name).map(Field::field_type)
    }

    fn field(&self, ctx: &Ctx, record: &Records, name: &str) -> R {
        let id = record.ids.first().copied().unwrap_or(0);
        Ok(
            match self.read(ctx, &record.model, id, name, &record.env)? {
                // A relation is read in the environment of its record.
                Value::Records(r) => {
                    Value::records(&r.model, r.ids.to_vec(), Rc::clone(&record.env))
                }
                value => value,
            },
        )
    }

    fn set_field(&self, ctx: &Ctx, record: &Records, name: &str, value: Value) -> R<()> {
        let model = &*record.model;
        // Outside of what computes it, an assignment is a `write`, which the
        // host may have rules for.
        let write = self.0.answers.get(format!("{model}.__set__").as_str());
        for id in record.ids.iter() {
            let Some(write) = write.filter(|_| *id > 0 && !self.is_held(model, *id, name)) else {
                self.assign(ctx, model, *id, name, &value, &record.env)?;
                continue;
            };
            let mut values = Dict::default();
            values.insert(Value::str(name), to_write(self.known(model, name)?, &value))?;
            let one = Records {
                ids: vec![*id].into(),
                ..record.clone()
            };
            write(self, ctx, &one, Args::new().pos(Value::dict(values)))?;
        }
        Ok(())
    }

    fn field_attr(&self, model: &str, name: &str, attr: &str) -> R {
        let field = self.known(model, name)?;
        match attr {
            "type" => Ok(Value::str(field.kind.as_str())),
            "name" => Ok(Value::str(name)),
            "comodel_name" => Ok(Value::str(field.comodel.as_str())),
            _ => Err(Exc::not_lowered(format!("{model}.{name}'s field.{attr}"))),
        }
    }

    fn field_call(&self, ctx: &Ctx, model: &str, name: &str, method: &str, args: Args) -> R {
        let field = self.known(model, name)?;
        match (method, &*args.pos) {
            ("convert_to_cache", [value, record]) if args.kw.is_empty() => {
                self.convert_field(ctx, field, record, value)
            }
            ("get_currency_field", [_]) => Ok(Value::str(field.currency_field.as_str())),
            ("convert_to_write", [value, _]) if args.kw.is_empty() => Ok(to_write(field, value)),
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
            "user" => Ok(single("res.users", self.0.user, &env)),
            "uid" => Ok(Value::Int(self.0.user)),
            "cr" => Ok(single(CURSOR, 1, &env)),
            "lang" => {
                let lang = env.context.get(&Value::str("lang")).cloned();
                Ok(lang.filter(Value::truthy).unwrap_or(Value::None))
            }
            "cache" => Ok(single(CACHE, 1, &env)),
            "execute_query_dict" => Ok(func(name, move |ctx, args| match &*args.pos {
                [Value::Sql(sql)] => {
                    let parameters = Value::list(sql.params.clone());
                    store.query(ctx, &sql.code, &parameters).map(Value::list)
                }
                _ => Err(Exc::type_error("execute_query_dict() takes SQL")),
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
                Ok(Value::None)
            })),
            _ => Err(Exc::not_lowered(format!("env.{name}"))),
        }
    }

    fn call(&self, ctx: &Ctx, records: &Records, name: &str, args: Args) -> R {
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
        if &*records.model == CURSOR {
            return self.cursor(ctx, name, &args);
        }
        if let Some(answer) = self.answer(&records.model, name) {
            return answer(self, ctx, records, args);
        }
        self.orm(ctx, records, name, args)
    }

    fn call_super(&self, ctx: &Ctx, records: &Records, name: &str, args: Args) -> R {
        self.orm(ctx, records, name, args)
    }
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

fn by_name<'a>(args: &'a Args, name: &str) -> Option<&'a Value> {
    args.kw.iter().find(|(n, _)| &**n == name).map(|(_, v)| v)
}

/// Fields that every record has of its own.
const OWN: &[&str] = &["create_date", "create_uid", "id", "write_date", "write_uid"];

impl Store {
    /// The ORM's own `create`, `write` and `unlink`, as `super()` reaches them
    /// from an answer or a compiled method that wraps one.
    pub fn orm(&self, ctx: &Ctx, records: &Records, name: &str, args: Args) -> R {
        let given = args.pos.first();
        match (name, given) {
            ("create", Some(Value::List(all))) => {
                let (model, env) = (&*records.model, &records.env);
                let all = all.borrow().clone();
                // All of them are there before an inverse method sees one.
                let mut made = Vec::new();
                for values in &all {
                    let id = self.begin(model);
                    made.push((id, self.assign_all(ctx, model, id, values, env)?));
                }
                self.protecting_each(model, &made, &|| {
                    let mut order: Vec<&Rc<str>> = Vec::new();
                    for name in made.iter().flat_map(|(_, names)| names) {
                        if !order.contains(&name) {
                            order.push(name);
                        }
                    }
                    for name in order {
                        for (id, _) in made.iter().filter(|(_, names)| names.contains(name)) {
                            self.inverse(ctx, model, *id, name, env)?;
                        }
                    }
                    Ok(())
                })?;
                for (id, names) in &made {
                    self.validate_new(ctx, model, *id, names)?;
                }
                let ids = made.into_iter().map(|(id, _)| id).collect();
                Ok(Value::records(model, ids, Rc::clone(env)))
            }
            ("create", Some(values)) => {
                let id = self.create(ctx, &records.model, values, &records.env)?;
                Ok(single(&records.model, id, &records.env))
            }
            ("write", Some(values)) => {
                for id in records.ids.iter() {
                    self.write(ctx, &records.model, *id, values, &records.env)?;
                }
                Ok(Value::Bool(true))
            }
            ("unlink", None) if records.ids.is_empty() => Ok(Value::Bool(true)),
            ("unlink", None) => {
                // Odoo writes everything out before it deletes.
                self.flush(ctx, None)?;
                records
                    .ids
                    .iter()
                    .for_each(|id| self.unlink(&records.model, *id));
                self.leave(&records.model, &records.ids)?;
                // And forgets everything it knew.
                self.read_again(ctx, &records.model)?;
                Ok(Value::Bool(true))
            }
            ("copy_data", given) => {
                self.copy_data(ctx, records, given.or(by_name(&args, "default")))
            }
            ("copy", given) => {
                let given = given.or(by_name(&args, "default")).cloned();
                let given = Args::new().pos(given.unwrap_or(Value::None));
                let one = Value::Records(Rc::new(records.clone()));
                let all = ops::call_method(ctx, &one, "copy_data", given)?;
                let none = Value::records(&records.model, Vec::new(), Rc::clone(&records.env));
                ops::call_method(ctx, &none, "create", Args::new().pos(all))
            }
            // A record that is not stored: only what it is given is of use.
            ("new", Some(values)) => {
                let below = self
                    .0
                    .rows
                    .borrow()
                    .get(&*records.model)
                    .and_then(|rows| rows.keys().next().copied());
                let id = below.unwrap_or(0).min(0) - 1;
                self.0
                    .rows
                    .borrow_mut()
                    .entry(records.model.to_string())
                    .or_default()
                    .insert(id, Row::new());
                let one = single(&records.model, id, &records.env);
                for item in
                    iter(&ops::call_method(ctx, values, "items", Args::new())?)?.collect()?
                {
                    let mut pair = ops::unpack(&item, 2)?;
                    if let (Some(name), Some(value)) = (pair.next(), pair.next()) {
                        let name = text(&name)?;
                        let value = self.convert(ctx, &one, &name, &value)?;
                        self.put(&records.model, id, &name, value);
                    }
                }
                Ok(one)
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
            ("_check_company_domain", Some(Value::Records(companies))) => {
                // The companies, and none for what all of them share.
                let ids = companies
                    .ids
                    .iter()
                    .map(|id| Value::Int(*id))
                    .chain([Value::Bool(false)]);
                let leaf = vec![
                    Value::str("company_id"),
                    Value::str("in"),
                    Value::list(ids.collect()),
                ];
                Ok(Value::list(vec![Value::tuple(leaf)]))
            }
            ("filtered_domain", Some(domain)) => {
                let kept = self.meeting(ctx, records, &iter(domain)?.collect()?)?;
                Ok(Value::records(
                    &records.model,
                    kept,
                    Rc::clone(&records.env),
                ))
            }
            ("search", Some(domain)) => self.search(ctx, records, domain, &args),
            // There is no database behind the records to fetch from or flush to.
            ("flush_model" | "flush_recordset", _) => {
                self.flush(ctx, Some(&records.model)).map(|()| Value::None)
            }
            ("fetch" | "invalidate_recordset", _) => Ok(Value::None),
            _ => Err(Exc::not_lowered(format!("{}.{name}()", records.model))),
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

    /// What becomes of the records that lead to deleted ones, as the foreign
    /// keys of the database say.
    fn leave(&self, model: &str, gone: &[i64]) -> R<()> {
        let mut empty = Vec::new();
        for (from, rows) in self.0.rows.borrow().iter() {
            for (name, field) in self.0.registry.fields(from) {
                if field.ondelete.is_empty() || field.comodel != model {
                    continue;
                }
                for (id, row) in rows.iter().filter(|(_, row)| row.present) {
                    let leads = matches!(row.slot(name), Some(Slot { value: Value::Records(r), .. })
                        if r.ids.iter().any(|id| gone.contains(id)));
                    if !leads {
                        continue;
                    }
                    if field.ondelete != "set null" {
                        return Err(Exc::not_lowered(format!(
                            "deleting what {from}({id}).{name} leads to"
                        )));
                    }
                    empty.push((from.clone(), *id, name.to_owned()));
                }
            }
        }
        for (model, id, name) in empty {
            self.load_null(&model, id, &name);
        }
        Ok(())
    }

    /// The records that meet every leaf.
    fn meeting(&self, ctx: &Ctx, records: &Records, leaves: &[Value]) -> R<Vec<i64>> {
        let mut kept = Vec::new();
        for id in records.ids.iter() {
            let one = single(&records.model, *id, &records.env);
            let mut all = true;
            for leaf in leaves {
                all = all && holds(ctx, &one, leaf)?;
            }
            if all {
                kept.push(*id);
            }
        }
        Ok(kept)
    }

    /// `model.search(domain, limit=n)` among the records loaded.
    fn search(&self, ctx: &Ctx, records: &Records, domain: &Value, args: &Args) -> R {
        let model = &*records.model;
        let whole = (model.to_owned(), "search".to_owned());
        if self
            .0
            .complete
            .as_ref()
            .is_some_and(|c| !c.contains(&whole))
        {
            return Err(Exc::not_lowered(format!(
                "not all {model} are loaded to search"
            )));
        }
        let limit = match &*args.kw {
            [] => usize::MAX,
            [(name, Value::Int(n))] if &**name == "limit" => usize::try_from(*n).unwrap_or(0),
            _ => {
                return Err(Exc::not_lowered(format!(
                    "{model}.search() with more than a limit"
                )))
            }
        };
        let mut leaves = iter(domain)?.collect()?;
        // Archived records are found only when asked for.
        let test = records.env.context.get(&Value::str("active_test"));
        if self.0.registry.field(model, "active").is_some() && test.is_none_or(Value::truthy) {
            leaves.push(Value::tuple(vec![
                Value::str("active"),
                Value::str("="),
                Value::Bool(true),
            ]));
        }
        let all = Records {
            ids: self.ids(model).into(),
            ..records.clone()
        };
        let kept = Records {
            ids: self.meeting(ctx, &all, &leaves)?.into(),
            ..all
        };
        let mut ids = self.ordered(ctx, model, &kept)?;
        ids.truncate(limit);
        Ok(Value::records(model, ids, Rc::clone(&records.env)))
    }

    fn query(&self, ctx: &Ctx, sql: &str, parameters: &Value) -> R<Vec<Value>> {
        match self.0.queries.iter().find(|(part, _)| sql.contains(part)) {
            Some((_, query)) => query(self, ctx, parameters),
            None => Err(Exc::not_lowered(format!("the query {sql}"))),
        }
    }

    fn cursor(&self, ctx: &Ctx, name: &str, args: &Args) -> R {
        match (name, &*args.pos) {
            ("execute", [Value::Str(sql), parameters]) => {
                let rows = self.query(ctx, sql, parameters)?;
                *self.0.fetched.borrow_mut() = rows;
                Ok(Value::None)
            }
            ("execute_values", [Value::Str(sql), rows]) => {
                self.query(ctx, sql, rows).map(|_| Value::None)
            }
            ("fetchall", []) => Ok(Value::list(self.0.fetched.take())),
            _ => Err(Exc::not_lowered(format!("env.cr.{name}()"))),
        }
    }
}
