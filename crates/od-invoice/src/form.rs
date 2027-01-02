//! The form of a move, a payment, a contact or a product, as somebody fills it in: a new one,
//! or one that is there.
//!
//! What the form has, what of it can be changed when and what a relation offers comes
//! from Odoo's view (`scripts/oracle/export_form.py`), and the conditions are compiled.
//! It is filled in as Odoo's web client does it, and its own `odoo.tests.Form`: the
//! client holds the values of all fields, those of the lines among them. Somebody changes
//! one, `onchange` says what follows, and what was changed is written at the end, without
//! what nobody may change now.
//!
//! What is held goes to the page and comes back with it ([`Form::state`]), as it stays in
//! the browser of Odoo's client. Who may write what is Odoo's to say when it is written.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::OnceLock;

use ruff_python_polyfill::{call, class, format, iter, ops, Args, Dict, Exc, Value, R};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};

use crate::lines::{self, Kind, Total};
use crate::read::{self, Named};
use crate::wizard::{Field, Input};
use crate::{behaviour, decode_json, i18n, note, Session, MOVE, PARTNER, PAYMENT, PRODUCT};

const LAYOUTS: [&str; 4] = [
    include_str!("../../../harvest/views/account_move_form.json"),
    include_str!("../../../harvest/views/account_payment_form.json"),
    include_str!("../../../harvest/views/res_partner_form.json"),
    include_str!("../../../harvest/views/product_template_form.json"),
];
/// The lines that somebody gives an invoice, and all those of an entry.
const ENTRY: &str = "line_ids";
/// How many records a list of choices has. Of more, somebody writes the name.
const CHOICES: usize = 80;
/// And how many are offered for what is written.
const OFFERS: usize = 300;
const MATCHES: usize = 20;

/// What the client holds of a field of the view, and what it does with it. A condition is
/// a number, or `true` for what always holds.
#[derive(Debug, Deserialize)]
struct Has {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    /// Whether `onchange` is asked after it.
    #[serde(default)]
    changes: bool,
    #[serde(default)]
    fixed: Json,
    /// Whether it is written although nobody may change it.
    #[serde(default)]
    sent: bool,
    #[serde(default)]
    hidden: Json,
    #[serde(default)]
    needed: Json,
    /// Of one of these all, for a field that not everybody has.
    groups: Option<Vec<Vec<String>>>,
    #[serde(default)]
    context: bool,
    /// The field of a line that leads back.
    back: Option<String>,
}

/// Where a field stands: its name, what hides it, what fixes it, what needs it, who sees
/// it, its captions, each with what hides it, the number of its domain, and the field that
/// says what it would be, or the kinds of a line that have nothing there, or the condition
/// for that.
#[derive(Debug, Deserialize)]
struct Stands(
    String,
    Json,
    Json,
    Json,
    Vec<String>,
    Vec<(Json, String)>,
    Option<i64>,
    Json,
);

#[derive(Debug, Deserialize)]
struct List {
    model: String,
    /// The method of the conditions of a line.
    tests: String,
    /// The tab that it stands in, if that has nothing else.
    caption: Option<String>,
    /// Who sees it there, and when nobody does.
    #[serde(default)]
    groups: Vec<String>,
    #[serde(default)]
    hidden: Json,
    fields: Vec<Has>,
    columns: Vec<Stands>,
    /// Those instead of them while somebody fills it in, where the client opens a line in a
    /// form of its own.
    #[serde(default)]
    edits: Vec<Stands>,
    /// Which of the columns are not shown unless somebody asks Odoo's client for them.
    aside: Vec<usize>,
    /// What can be added: what the button says, and the kind of the line.
    creates: Vec<(String, Option<String>)>,
}

impl List {
    /// A form of its own hides none of its fields that way.
    fn aside(&self, is_filled_in: bool) -> &[usize] {
        match is_filled_in && !self.edits.is_empty() {
            true => &[],
            false => &self.aside,
        }
    }

    fn columns(&self, is_filled_in: bool) -> &[Stands] {
        match is_filled_in && !self.edits.is_empty() {
            true => &self.edits,
            false => &self.columns,
        }
    }
}

#[derive(Debug, Deserialize)]
struct Layout {
    model: String,
    /// The view, by which its captions are known.
    view: String,
    /// How the code of its conditions calls a record.
    own: String,
    /// The methods of its conditions, of its domains and of its contexts.
    tests: String,
    domain: String,
    context: String,
    fields: Vec<Has>,
    head: Vec<Stands>,
    /// Those of them that are an address, whose order follows the country of the company.
    #[serde(default)]
    address: Vec<String>,
    more: Vec<(Json, String, Vec<Stands>)>,
    /// Whether the first of these is the tab that is open.
    #[serde(default)]
    opens: bool,
    /// The numbers of it that are shown as amounts: the field of their currency, and
    /// whether they keep their own digits.
    #[serde(default)]
    money: BTreeMap<String, (String, bool)>,
    lists: BTreeMap<String, List>,
}

fn layouts() -> Result<&'static [Layout], String> {
    static KNOWN: OnceLock<Result<Vec<Layout>, String>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| {
        let read = |text| serde_json::from_str(text).map_err(|e| e.to_string());
        LAYOUTS.into_iter().map(read).collect()
    });
    known.as_deref().map_err(Clone::clone)
}

fn layout(model: &str) -> R<&'static Layout> {
    let known = layouts().map_err(|e| wrong(&e))?.iter();
    let mut known = known.filter(|of| of.model == model);
    known.next().ok_or_else(|| wrong(model))
}

/// The fields that the form of this model shows, or nothing where there is none.
///
/// # Errors
///
/// When a layout is none.
pub fn shown_fields(model: &str) -> Result<Vec<String>, String> {
    let of = layouts()?.iter().find(|of| of.model == model);
    let more = of.into_iter().flat_map(|of| &of.more);
    let stands = of.into_iter().flat_map(|of| &of.head);
    let mut all: Vec<String> = Vec::new();
    let names = stands.chain(more.flat_map(|(.., all)| all)).map(|of| &of.0);
    for name in names.chain(of.into_iter().flat_map(|of| of.lists.keys())) {
        if !all.contains(name) {
            all.push(name.clone());
        }
    }
    Ok(all)
}

fn wrong(what: &str) -> Exc {
    Exc::type_error(format!("a form: {what}"))
}

/// One thing that somebody does in the form.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// A field gets this value: of a relation the id, or the ids.
    Set(String, Json),
    /// A line more in this list, of this kind if it is no usual one.
    Add(String, Option<String>),
    /// A field of a line gets this value.
    Line(String, usize, String, Json),
    /// A line goes.
    Drop(String, usize),
}

/// The value of a field.
#[derive(Debug, Clone)]
enum Held {
    One(Value),
    /// The ids of a relation, and those that are stored. Below zero is a line of the form
    /// that is not stored yet, by the number of its key.
    Many(Vec<i64>, Vec<i64>),
    /// The lines, and the ids of those that are stored.
    Lines(Vec<(Key, Sheet)>, Vec<i64>),
}

/// Which line: a record, or one that is not stored yet.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Key {
    Id(i64),
    New(String),
}

impl Key {
    fn value(&self) -> Value {
        match self {
            Self::Id(id) => Value::Int(*id),
            Self::New(name) => Value::str(name.as_str()),
        }
    }

    fn is(&self, value: &Value) -> bool {
        self.value().py_eq(value)
    }

    fn said(&self) -> String {
        match self {
            Self::Id(id) => id.to_string(),
            Self::New(name) => name.clone(),
        }
    }
}

fn new_key(number: i64) -> Key {
    Key::New(format!("virtual_{number}"))
}

/// The number of such a key.
fn number_of(key: &Value) -> Option<i64> {
    match key {
        Value::Str(key) => key.strip_prefix("virtual_")?.parse().ok(),
        _ => None,
    }
}

/// What the client holds of a record, and what of it is to be written.
#[derive(Debug, Clone, Default)]
struct Sheet {
    held: HashMap<String, Held>,
    changed: BTreeSet<String>,
}

impl Sheet {
    fn one(&self, name: &str) -> Value {
        match self.held.get(name) {
            Some(Held::One(value)) => value.clone(),
            _ => Value::Bool(false),
        }
    }

    fn told(&self, name: &str) -> String {
        match self.one(name) {
            Value::Str(text) => text.to_string(),
            _ => String::new(),
        }
    }

    fn lines(&self, name: &str) -> &[(Key, Sheet)] {
        match self.held.get(name) {
            Some(Held::Lines(rows, _)) => rows,
            _ => &[],
        }
    }

    fn lines_mut(&mut self, name: &str) -> R<&mut Vec<(Key, Sheet)>> {
        match self.held.get_mut(name) {
            Some(Held::Lines(rows, _)) => Ok(rows),
            _ => Err(wrong(&format!("it has no {name}"))),
        }
    }
}

/// What values are for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum For {
    Onchange,
    Save,
}

/// The fields of a level that this user has, and the method of its conditions.
struct Level {
    model: &'static str,
    /// The field of the move that has these lines, and nothing for the move.
    of: &'static str,
    fields: Vec<&'static Has>,
    tests: &'static str,
    named: HashMap<String, Named>,
}

impl Level {
    fn has(&self, name: &str) -> Option<&'static Has> {
        self.fields.iter().find(|of| of.name == name).copied()
    }
}

/// The conditions of a level, evaluated.
struct Tests(Vec<Value>);

impl Tests {
    fn hold(&self, of: &Json) -> R<bool> {
        match of {
            Json::Null => Ok(false),
            Json::Bool(always) => Ok(*always),
            of => {
                let at = of.as_u64().and_then(|at| usize::try_from(at).ok());
                let given = at.and_then(|at| self.0.get(at)).map(Value::truthy);
                given.ok_or_else(|| wrong("no such condition"))
            }
        }
    }
}

/// What the page of a form shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The number, or nothing of one that has none yet.
    pub name: String,
    pub head: Vec<Field>,
    pub lists: Vec<Lines>,
    pub totals: Vec<Total>,
    /// What Odoo has in a tab of its own, by its caption.
    pub more: Vec<(String, Vec<Field>)>,
    /// What of it is open at first stands above the lists.
    pub first: Option<(String, Vec<Field>)>,
    /// What a field that takes a name offers: [`Input::Find`] has the number of a list.
    pub offers: Vec<Vec<String>>,
    /// What Odoo says about the last change.
    pub warning: Option<String>,
    /// What is held, which comes back with the page.
    pub state: String,
    /// Whether the lists have all their columns, or `None` where there are no others.
    pub wide: Option<bool>,
}

/// A list of lines on the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lines {
    pub name: String,
    pub caption: String,
    pub columns: Vec<read::Label>,
    pub rows: Vec<Row>,
    /// The buttons that add a line: what each sends and what it says.
    pub adds: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// By which the page names it.
    pub key: String,
    pub kind: Kind,
    /// One for each column, or nothing where the line has none.
    pub cells: Vec<Option<Field>>,
}

/// What of a page that was sent is not clear.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The name of the field on the page.
    pub name: String,
    pub caption: String,
    pub why: Why,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// It is empty and may not be.
    Missing,
    /// It can not be this.
    Wrong(String),
    /// Nothing has this name.
    Unknown(String),
    /// Several have it, by id and name.
    Several(Vec<(String, String)>),
}

/// Records by their id and name.
type Names = Rc<Vec<(i64, String)>>;

pub(crate) struct Form<'a> {
    session: &'a Session,
    layout: &'static Layout,
    /// The move, or none for a new one, in the context of the form.
    record: Value,
    id: Option<i32>,
    sheet: Sheet,
    /// How many lines were new so far.
    made: usize,
    head: Level,
    lists: BTreeMap<&'static str, Level>,
    warning: Option<String>,
    /// Whether it is only looked at.
    fixed: bool,
    /// Whether the page has the columns too that are only there on demand.
    wide: bool,
    groups: RefCell<HashMap<String, bool>>,
    /// What relations offer, by what was asked.
    known: RefCell<HashMap<String, Names>>,
}

fn part(of: &Value, name: &str) -> Option<Value> {
    match of {
        Value::Dict(of) => of.borrow().get(&Value::str(name)).cloned(),
        _ => None,
    }
}

/// A value as the client gets it, by way of JSON.
fn told(value: &Value) -> R<Value> {
    Ok(match value {
        Value::None => Value::Bool(false),
        Value::Markup(text) => Value::Str(Rc::clone(text)),
        Value::Date(_) | Value::DateTime(_) => Value::str(format::str(value)),
        Value::List(_) | Value::Tuple(_) => {
            let all = iter(value)?.collect()?;
            Value::list(all.iter().map(told).collect::<R<_>>()?)
        }
        Value::Dict(of) => within(&of.borrow())?,
        Value::FrozenDict(of) => within(of)?,
        Value::Bool(_) | Value::Int(_) | Value::Float(_) | Value::Str(_) => value.clone(),
        other => return Err(Exc::not_lowered(format!("a form that holds {other:?}"))),
    })
}

fn within(of: &Dict) -> R<Value> {
    let mut all = Dict::default();
    for (key, value) in &of.map {
        let key = match &key.0 {
            Value::Str(_) => key.0.clone(),
            other => Value::str(format::str(other)),
        };
        all.insert(key, told(value)?)?;
    }
    Ok(Value::dict(all))
}

/// The same as JSON.
fn encode(value: &Value) -> R<Json> {
    Ok(match value {
        Value::None => Json::Null,
        Value::Bool(is) => (*is).into(),
        Value::Int(of) => (*of).into(),
        Value::Float(of) => {
            let of = serde_json::Number::from_f64(*of);
            Json::Number(of.ok_or_else(|| wrong("no number"))?)
        }
        Value::Str(text) => (**text).into(),
        Value::List(of) => Json::Array(of.borrow().iter().map(encode).collect::<R<_>>()?),
        Value::Dict(of) => {
            let one = |(key, value): (&ruff_python_polyfill::Key, &Value)| {
                Ok((format::str(&key.0), encode(value)?))
            };
            Json::Object(of.borrow().map.iter().map(one).collect::<R<_>>()?)
        }
        other => return Err(wrong(&format!("{other:?} is held"))),
    })
}

fn ids_of(value: &Value) -> R<Vec<i64>> {
    if matches!(value, Value::None | Value::Bool(false)) {
        return Ok(Vec::new());
    }
    let id = |id: &Value| match id {
        Value::Int(id) => Ok(*id),
        other => Err(wrong(&format!("the id {other:?}"))),
    };
    iter(value)?.collect()?.iter().map(id).collect()
}

fn command(what: i64, id: Value, values: Value) -> Value {
    Value::tuple(vec![Value::Int(what), id, values])
}

/// What a command of Odoo does, a number with a name there, and the rest of it.
fn told_command(command: &Value) -> R<(i64, Vec<Value>)> {
    let mut parts = iter(command)?.collect()?;
    let what = (0..=6).find(|what| parts.first().is_some_and(|of| of.py_eq(&Value::Int(*what))));
    let what = what.ok_or_else(|| wrong(&format!("the command {command:?}")))?;
    Ok((what, parts.split_off(1)))
}

/// A name without the address below it.
fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or_default().trim()
}

/// The paragraphs of a note, if it has nothing else.
fn plain_note(html: &str) -> Option<String> {
    if html.is_empty() {
        return Some(String::new());
    }
    if !note::is_rendered(html) || html.contains("<h") {
        return None;
    }
    let inner = html.strip_prefix("<p>")?.strip_suffix("</p>")?;
    let text = inner.replace("</p><p>", "\n");
    let text = text.replace("&lt;", "<").replace("&gt;", ">");
    Some(text.replace("&nbsp;", "\u{a0}").replace("&amp;", "&"))
}

/// A paragraph for each line that somebody wrote.
fn as_note(text: &str) -> R<Value> {
    let text = text.trim_end();
    if text.is_empty() {
        return Ok(Value::Bool(false));
    }
    let mut html = String::new();
    for line in text.lines() {
        let line = note::filters::text(line).map_err(|e| wrong(&e.to_string()))?;
        html.extend(["<p>", &line, "</p>"]);
    }
    Ok(Value::str(html))
}

impl<'a> Form<'a> {
    /// The form of a new record, or of the one with this `id`.
    fn open(session: &'a Session, model: &'static str, id: Option<i32>, context: &Json) -> R<Self> {
        let mut form = Self::empty(session, model, id, context)?;
        match id {
            None => {
                form.sheet
                    .held
                    .insert("id".to_owned(), Held::One(Value::Bool(false)));
                form.onchange(None)?;
                let Self {
                    sheet, head, lists, ..
                } = &mut form;
                complete(sheet, head, lists);
            }
            Some(_) => form.load()?,
        }
        Ok(form)
    }

    /// Read what is there.
    fn load(&mut self) -> R<()> {
        let read = Args::new().pos(self.spec()?);
        let given = self.session.call(&self.record, "web_read", read)?;
        let given = iter(&given)?.collect()?;
        let [given] = &given[..] else {
            return Err(wrong("there is no such record"));
        };
        self.sheet = self.read(&self.head, given)?;
        Ok(())
    }

    fn empty(
        session: &'a Session,
        model: &'static str,
        id: Option<i32>,
        context: &Json,
    ) -> R<Self> {
        let layout = layout(model)?;
        let ids: Vec<i32> = id.into_iter().collect();
        let mut record = session.records(model, &ids);
        if let Some(context) = context.as_object().filter(|all| !all.is_empty()) {
            let mut more = Dict::default();
            for (name, value) in context {
                more.insert(Value::str(&**name), session.argument(value)?)?;
            }
            record = session.with_context(&record, &Value::dict(more))?;
        }
        let mut form = Self {
            session,
            layout,
            record,
            id,
            sheet: Sheet::default(),
            made: 0,
            head: Level {
                model,
                of: "",
                fields: Vec::new(),
                tests: &layout.tests,
                named: HashMap::new(),
            },
            lists: BTreeMap::new(),
            warning: None,
            fixed: false,
            wide: false,
            groups: RefCell::default(),
            known: RefCell::default(),
        };
        form.head.fields = form.fields(model, &layout.fields)?;
        for (name, list) in &layout.lists {
            if form.head.has(name).is_none() {
                continue;
            }
            let level = Level {
                model: &list.model,
                of: name,
                fields: form.fields(&list.model, &list.fields)?,
                tests: &list.tests,
                named: HashMap::new(),
            };
            form.lists.insert(name, level);
        }
        Ok(form)
    }

    /// Of these the fields that the user gets from Odoo on this database.
    fn fields(&self, model: &str, all: &'static [Has]) -> R<Vec<&'static Has>> {
        // An addon that is not installed has none.
        let there = |of: &&Has| {
            let registry = self.session.store.registry();
            registry.field(model, &of.name).is_some()
        };
        let names = all.iter().filter(there);
        let names = names.map(|of| Value::str(of.name.as_str())).collect();
        let only = Value::list(vec![Value::str("type")]);
        let asked = Args::new().pos(Value::list(names)).pos(only);
        let said = self
            .session
            .call(&self.session.records(model, &[]), "fields_get", asked)?;
        let mut kept = Vec::new();
        for of in all {
            let sees = match &of.groups {
                None => true,
                Some(any) => {
                    let mut sees = false;
                    for all in any {
                        sees = sees || self.is_in(all)?;
                    }
                    sees
                }
            };
            if sees && of.name != "id" && part(&said, &of.name).is_some() {
                kept.push(of);
            }
        }
        Ok(kept)
    }

    /// Whether the user is in one of each of these groups.
    fn is_in(&self, groups: &[String]) -> R<bool> {
        let session = self.session;
        for group in groups {
            if let Some(is) = self.groups.borrow().get(group) {
                if *is {
                    continue;
                }
                return Ok(false);
            }
            let user = ops::attr(&session.ctx, &self.record, "env")?;
            let user = ops::attr(&session.ctx, &user, "user")?;
            let asked = Args::new().pos(Value::str(group.as_str()));
            let is = session.call(&user, "has_groups", asked)?.truthy();
            self.groups.borrow_mut().insert(group.clone(), is);
            if !is {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// What is asked of Odoo.
    fn spec(&self) -> R {
        let mut all = Dict::default();
        for of in &self.head.fields {
            let mut one = Dict::default();
            if let Some(list) = self.lists.get(&*of.name) {
                one.insert(Value::str("fields"), self.spec_of(list)?)?;
            }
            all.insert(Value::str(of.name.as_str()), Value::dict(one))?;
        }
        Ok(Value::dict(all))
    }

    fn spec_of(&self, level: &Level) -> R {
        let mut all = Dict::default();
        for of in &level.fields {
            all.insert(Value::str(of.name.as_str()), Value::dict(Dict::default()))?;
        }
        Ok(Value::dict(all))
    }

    fn is_several(&self, level: &Level, of: &Has) -> bool {
        matches!(&*of.kind, "many2many" | "one2many")
            && !(level.of.is_empty() && self.lists.contains_key(&*of.name))
    }

    /// What `web_read` gave of a record.
    fn read(&self, level: &Level, given: &Value) -> R<Sheet> {
        let mut sheet = Sheet::default();
        if let Some(id) = part(given, "id") {
            sheet.held.insert("id".to_owned(), Held::One(id));
        }
        for of in &level.fields {
            let value = part(given, &of.name).unwrap_or(Value::Bool(false));
            let held = if self.is_several(level, of) {
                let ids = ids_of(&value)?;
                Held::Many(ids.clone(), ids)
            } else if of.kind == "one2many" {
                let list = &self.lists[&*of.name];
                let (mut rows, mut ids) = (Vec::new(), Vec::new());
                if value.truthy() {
                    for line in iter(&value)?.collect()? {
                        let Some(Value::Int(id)) = part(&line, "id") else {
                            return Err(wrong("a line without an id"));
                        };
                        ids.push(id);
                        rows.push((Key::Id(id), self.read(list, &line)?));
                    }
                }
                Held::Lines(rows, ids)
            } else {
                Held::One(told(&value)?)
            };
            sheet.held.insert(of.name.clone(), held);
        }
        Ok(sheet)
    }

    /// All values, as a condition sees them.
    fn all(&self, sheet: &Sheet) -> R<Value> {
        let mut all = Dict::default();
        for (name, held) in &sheet.held {
            let value = match held {
                Held::One(value) => value.clone(),
                Held::Many(ids, _) => Value::list(ids.iter().map(|id| Value::Int(*id)).collect()),
                Held::Lines(rows, _) => {
                    Value::list(rows.iter().map(|(key, _)| key.value()).collect())
                }
            };
            all.insert(Value::str(name.as_str()), value)?;
        }
        Ok(Value::dict(all))
    }

    fn context(&self, records: &Value) -> R<Value> {
        let mut all = Dict::default();
        if let Value::Records(records) = records {
            ops::update(
                &mut all,
                &Value::FrozenDict(Rc::clone(&records.env.context)),
            )?;
        }
        Ok(Value::dict(all))
    }

    /// The conditions of the move, or of a line of it.
    fn tests(&self, level: &Level, line: Option<&Sheet>) -> R<Tests> {
        let session = self.session;
        let views = session.records("ir.ui.view", &[]);
        let mut args = Args::new();
        if let Some(line) = line {
            args = args.pos(self.all(line)?);
        }
        let args = args
            .pos(self.all(&self.sheet)?)
            .pos(self.context(&self.record)?);
        let given = session.call(&views, level.tests, args)?;
        Ok(Tests(iter(&given)?.collect()?))
    }

    /// The values that were changed, as they are sent.
    fn values(&self, level: &Level, sheet: &Sheet, what: For) -> R<Dict> {
        let tests = match what {
            For::Onchange => None,
            For::Save if level.of.is_empty() => Some(self.tests(level, None)?),
            For::Save => Some(self.tests(level, Some(sheet))?),
        };
        let mut all = Dict::default();
        for of in &level.fields {
            let Some(held) = sheet.held.get(&of.name) else {
                continue;
            };
            if !sheet.changed.contains(&of.name) {
                continue;
            }
            if let Some(tests) = &tests {
                if !of.sent && tests.hold(&of.fixed)? {
                    continue;
                }
            }
            let value = match held {
                Held::One(value) => value.clone(),
                Held::Many(ids, given) => {
                    let mut commands = Vec::new();
                    for id in ids.iter().filter(|id| !given.contains(id)) {
                        commands.push(match id {
                            ..0 => command(0, new_key(-id).value(), Value::dict(Dict::default())),
                            _ => command(4, Value::Int(*id), Value::Int(0)),
                        });
                    }
                    for id in given.iter().filter(|id| !ids.contains(id)) {
                        commands.push(command(3, Value::Int(*id), Value::Int(0)));
                    }
                    Value::list(commands)
                }
                Held::Lines(rows, given) => {
                    let list = &self.lists[&*of.name];
                    let mut commands = Vec::new();
                    for (key, line) in rows {
                        let id = key.value();
                        if let Key::New(_) = key {
                            let values = self.values(list, line, what)?;
                            commands.push(command(0, id, Value::dict(values)));
                            continue;
                        }
                        if !given.iter().any(|known| *key == Key::Id(*known)) {
                            commands.push(command(4, id.clone(), Value::Int(0)));
                        }
                        if !line.changed.is_empty() {
                            let values = self.values(list, line, what)?;
                            // Where only what nobody saves has changed, Odoo's client
                            // sends nothing.
                            if !matches!(what, For::Save) || !values.map.is_empty() {
                                commands.push(command(1, id, Value::dict(values)));
                            }
                        }
                    }
                    for id in given {
                        if !rows.iter().any(|(key, _)| *key == Key::Id(*id)) {
                            commands.push(command(2, Value::Int(*id), Value::Int(0)));
                        }
                    }
                    Value::list(commands)
                }
            };
            all.insert(Value::str(of.name.as_str()), value)?;
        }
        Ok(all)
    }

    /// What the view adds to the context after this field.
    fn context_of(&self, of: &str, name: &str, line: &Value, records: &Value) -> R<Value> {
        let session = self.session;
        let views = session.records("ir.ui.view", &[]);
        let args = Args::new()
            .pos(Value::str(if of.is_empty() {
                &self.layout.own
            } else {
                of
            }))
            .pos(Value::str(name))
            .pos(line.clone())
            .pos(self.all(&self.sheet)?)
            .pos(self.context(records)?);
        session.call(&views, &self.layout.context, args)
    }

    /// Ask what follows, and say what there is to say.
    fn ask(&mut self, records: &Value, values: Dict, name: Option<&str>, spec: Value) -> R {
        let names = name.map(Value::str).into_iter().collect();
        let asked = Args::new()
            .pos(Value::dict(values))
            .pos(Value::list(names))
            .pos(spec);
        let given = self.session.call(records, "onchange", asked)?;
        let warning = part(&given, "warning");
        if let Some(said) = warning.and_then(|warning| part(&warning, "message")) {
            self.warning = Some(read::text(&said)?);
        }
        Ok(part(&given, "value").unwrap_or_else(|| Value::dict(Dict::default())))
    }

    /// This field of the move was changed, or the form opens.
    fn onchange(&mut self, name: Option<&str>) -> R<()> {
        let mut records = self.record.clone();
        if let Some(name) = name {
            self.sheet.changed.insert(name.to_owned());
            let of = self.head.has(name).ok_or_else(|| wrong("no such field"))?;
            if !of.changes {
                return Ok(());
            }
            if of.context {
                let more = self.context_of("", name, &Value::None, &records)?;
                records = self.session.with_context(&records, &more)?;
            }
        }
        let values = self.values(&self.head, &self.sheet, For::Onchange)?;
        let given = self.ask(&records, values, name, self.spec()?)?;
        let mut sheet = std::mem::take(&mut self.sheet);
        let done = self.apply(&self.head, &mut sheet, &given);
        self.sheet = sheet;
        self.made += done?;
        Ok(())
    }

    /// Take over what `onchange` gave. The answer is how many lines are new.
    fn apply(&self, level: &Level, sheet: &mut Sheet, given: &Value) -> R<usize> {
        let mut made = 0;
        let Value::Dict(given) = given else {
            return Ok(0);
        };
        for (name, value) in &given.borrow().map {
            let name = read::text(&name.0)?;
            let Some(of) = level.has(&name) else {
                continue;
            };
            if self.is_several(level, of) {
                let (mut ids, known) = match sheet.held.remove(&name) {
                    Some(Held::Many(ids, known)) => (ids, known),
                    _ => (Vec::new(), Vec::new()),
                };
                for command in iter(value)?.collect()? {
                    let (what, mut parts) = told_command(&command)?;
                    if let Some(new) = parts.first_mut() {
                        if let Some(number) = number_of(new) {
                            *new = Value::Int(-number);
                        }
                    }
                    match (what, &parts[..]) {
                        (0 | 4, [Value::Int(id), ..]) if !ids.contains(id) => ids.push(*id),
                        (0 | 1 | 4, [Value::Int(_), ..]) => {}
                        (2 | 3, [Value::Int(id), ..]) => ids.retain(|known| known != id),
                        _ => return Err(wrong(&format!("the command {command:?} for {name}"))),
                    }
                }
                sheet.held.insert(name.clone(), Held::Many(ids, known));
            } else if of.kind == "one2many" {
                let list = &self.lists[&*name];
                let (mut rows, known) = match sheet.held.remove(&name) {
                    Some(Held::Lines(rows, known)) => (rows, known),
                    _ => (Vec::new(), Vec::new()),
                };
                for command in iter(value)?.collect()? {
                    let (what, parts) = told_command(&command)?;
                    let [id, rest @ ..] = &parts[..] else {
                        return Err(wrong("a command"));
                    };
                    let at = rows.iter().position(|(key, _)| key.is(id));
                    let values = rest.first().cloned().unwrap_or(Value::None);
                    match (what, at) {
                        (0, _) => {
                            let mut line = Sheet::default();
                            line.held
                                .insert("id".to_owned(), Held::One(Value::Bool(false)));
                            for of in &list.fields {
                                let none = match self.is_several(list, of) {
                                    true => Held::Many(Vec::new(), Vec::new()),
                                    false => Held::One(Value::Bool(false)),
                                };
                                line.held.insert(of.name.clone(), none);
                            }
                            self.apply(list, &mut line, &values)?;
                            line.changed = line.held.keys().cloned().collect();
                            rows.push((self.new_key(made), line));
                            made += 1;
                        }
                        (1, Some(at)) => {
                            self.apply(list, &mut rows[at].1, &values)?;
                        }
                        (2 | 3, Some(at)) => {
                            rows.remove(at);
                        }
                        (4, None) => {
                            let Value::Int(id) = id else {
                                return Err(wrong("a line to link"));
                            };
                            rows.push((Key::Id(*id), self.read(list, &values)?));
                        }
                        (4, Some(_)) => {}
                        _ => return Err(wrong(&format!("the command {what} for {name}"))),
                    }
                }
                sheet.held.insert(name.clone(), Held::Lines(rows, known));
            } else {
                sheet.held.insert(name.clone(), Held::One(told(value)?));
            }
            sheet.changed.insert(name);
        }
        Ok(made)
    }

    fn new_key(&self, more: usize) -> Key {
        new_key((self.made + more + 1) as i64)
    }

    /// The model of the lines, in the context that the view gives them.
    fn lines_of(&self, name: &str, kind: Option<&str>) -> R<Value> {
        let session = self.session;
        let model = self
            .lists
            .get(name)
            .ok_or_else(|| wrong("no such list"))?
            .model;
        let lines = Value::records(model, Vec::new(), env_of(&self.record)?);
        let more = self.context_of("", name, &Value::None, &self.record)?;
        let lines = session.with_context(&lines, &more)?;
        let Some(kind) = kind else {
            return Ok(lines);
        };
        let mut own = Dict::default();
        own.insert(Value::str("default_display_type"), Value::str(kind))?;
        session.with_context(&lines, &Value::dict(own))
    }

    /// What follows from a change in a line, or from a new one.
    fn line_onchange(
        &mut self,
        list: &str,
        key: &Key,
        mut line: Sheet,
        name: Option<&str>,
        kind: Option<&str>,
    ) -> R<Sheet> {
        let level = self.lists.get(list).ok_or_else(|| wrong("no such list"))?;
        let mut records = self.lines_of(list, kind)?;
        if let Key::Id(id) = key {
            records = Value::records(level.model, vec![*id], env_of(&records)?);
        }
        if let Some(name) = name {
            line.changed.insert(name.to_owned());
            let of = level
                .has(name)
                .ok_or_else(|| wrong("no such field of a line"))?;
            if !of.changes {
                return Ok(line);
            }
            if of.context {
                let more = self.context_of(list, name, &self.all(&line)?, &records)?;
                records = self.session.with_context(&records, &more)?;
            }
        }
        let mut values = self.values(level, &line, For::Onchange)?;
        let back = self.head.has(list).and_then(|of| of.back.as_deref());
        if let Some(back) = back {
            let mut of = self.values(&self.head, &self.sheet, For::Onchange)?;
            if let Some(id) = self.id {
                of.insert(Value::str("id"), Value::Int(id.into()))?;
            }
            values.insert(Value::str(back), Value::dict(of))?;
        }
        let spec = self.spec_of(level)?;
        let given = self.ask(&records, values, name, spec)?;
        let level = &self.lists[list];
        self.apply(level, &mut line, &given)?;
        Ok(line)
    }

    /// What of a record is empty and may not be.
    fn empty_ones(&self, level: &Level, line: Option<&Sheet>) -> R<Vec<&'static str>> {
        let tests = self.tests(level, line)?;
        let sheet = line.unwrap_or(&self.sheet);
        let mut all = Vec::new();
        for of in &level.fields {
            let is_empty = matches!(
                sheet.held.get(&of.name),
                Some(Held::One(Value::Bool(false)))
            );
            if is_empty
                && of.kind != "boolean"
                && !tests.hold(&of.hidden)?
                && tests.hold(&of.needed)?
            {
                all.push(&*of.name);
            }
        }
        Ok(all)
    }

    /// The value of a field from what a step says.
    fn given(&self, of: &Has, value: &Json) -> R<Held> {
        if let Json::Array(_) = value {
            return Ok(Held::Many(ids_of(&decode_json(value))?, Vec::new()));
        }
        Ok(Held::One(match (&*of.kind, value) {
            ("html", Json::String(text)) => as_note(text)?,
            (_, Json::Null) => Value::Bool(false),
            ("float" | "monetary", Json::Number(number)) => {
                Value::Float(number.as_f64().ok_or_else(|| wrong("no number"))?)
            }
            _ => decode_json(value),
        }))
    }

    /// Whether somebody can change the field now: of the move, or of a line.
    fn offers(&self, list: Option<(&str, &Sheet)>, name: &str) -> R<bool> {
        let layout = self.layout;
        let of_move = self.tests(&self.head, None)?;
        let may = |tests: &Tests, of: &Stands| {
            R::Ok(of.0 == name && !tests.hold(&of.1)? && !tests.hold(&of.2)? && self.is_in(&of.4)?)
        };
        let Some((list, line)) = list else {
            let more = layout.more.iter().flat_map(|(.., all)| all);
            for of in layout.head.iter().chain(more) {
                if self.head.has(name).is_some() && may(&of_move, of)? {
                    return Ok(true);
                }
            }
            return Ok(false);
        };
        let Some(level) = self
            .lists
            .get(list)
            .filter(|level| level.has(name).is_some())
        else {
            return Ok(false);
        };
        if !self.may_edit(list, &of_move)? {
            return Ok(false);
        }
        let tests = self.tests(level, Some(line))?;
        for of in layout.lists[list].columns(true) {
            // What says what it would be, or for which kinds it is not, hides nothing.
            if may(&tests, of)? && !(of.7.is_u64() && tests.hold(&of.7)?) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether the lines of this list can be changed now. Those of an invoice are its
    /// invoice lines: the other ones follow from them.
    fn may_edit(&self, list: &str, of_move: &Tests) -> R<bool> {
        let Some(of) = self.head.has(list) else {
            return Ok(false);
        };
        Ok(self.is_shown(list) && !of_move.hold(&of.fixed)? && !of_move.hold(&of.hidden)?)
    }

    /// Whether the page has this list: of an invoice its invoice lines, and of an entry all.
    fn is_shown(&self, list: &str) -> bool {
        let is_entry = || self.sheet.told("move_type") == "entry";
        self.head.model != MOVE || (list == ENTRY) == is_entry()
    }

    fn line(&self, list: &str, at: usize) -> R<&(Key, Sheet)> {
        let found = self.sheet.lines(list).get(at);
        found.ok_or_else(|| wrong(&format!("no line {at} of {list}")))
    }

    /// Do a step, as somebody does it who sees what follows before the next one.
    pub(crate) fn step(&mut self, step: &Step) -> R<()> {
        let refused = |what: &str| wrong(&format!("{what} cannot be changed now"));
        match step {
            Step::Set(name, value) => {
                if !self.offers(None, name)? {
                    return Err(refused(name));
                }
                let of = self.head.has(name).ok_or_else(|| refused(name))?;
                let value = self.given(of, value)?;
                if has_all(&self.sheet, name, &value) {
                    return Ok(());
                }
                put(&mut self.sheet, name, value);
                self.onchange(Some(name))
            }
            Step::Line(list, at, name, value) => {
                let (key, mut line) = self.line(list, *at)?.clone();
                if !self.offers(Some((list, &line)), name)? {
                    return Err(refused(name));
                }
                let level = &self.lists[&**list];
                let of = level.has(name).ok_or_else(|| refused(name))?;
                let value = self.given(of, value)?;
                if !has_all(&line, name, &value) {
                    put(&mut line, name, value);
                    let line = self.line_onchange(list, &key, line, Some(name), None)?;
                    self.sheet.lines_mut(list)?[*at].1 = line;
                }
                self.after_line(list, *at)
            }
            Step::Add(list, kind) => {
                if !self.may_edit(list, &self.tests(&self.head, None)?)? {
                    return Err(refused(list));
                }
                let known = self.layout.lists[&**list].creates.iter();
                if kind.is_some() && !known.clone().any(|(_, known)| known == kind) {
                    return Err(refused(list));
                }
                let key = self.new_key(0);
                let mut line = Sheet::default();
                line.held
                    .insert("id".to_owned(), Held::One(Value::Bool(false)));
                let mut line = self.line_onchange(list, &key, line, None, kind.as_deref())?;
                let level = &self.lists[&**list];
                complete(&mut line, level, &BTreeMap::new());
                // It stands below the others.
                if list != ENTRY && level.has("sequence").is_some() {
                    let last = self.sheet.lines(list).iter();
                    let last = last.filter_map(|(_, line)| match line.one("sequence") {
                        Value::Int(at) => Some(at),
                        _ => None,
                    });
                    if let Some(last) = last.max() {
                        line.held
                            .insert("sequence".to_owned(), Held::One(Value::Int(last + 1)));
                    }
                }
                line.changed = line.held.keys().cloned().collect();
                self.made += 1;
                let rows = self.sheet.lines_mut(list)?;
                rows.push((key, line));
                let at = rows.len() - 1;
                self.after_line(list, at)
            }
            Step::Drop(list, at) => {
                if !self.may_edit(list, &self.tests(&self.head, None)?)? {
                    return Err(refused(list));
                }
                self.line(list, *at)?;
                self.sheet.lines_mut(list)?.remove(*at);
                self.onchange(Some(list))
            }
        }
    }

    /// The move follows a line, once that has all it needs.
    fn after_line(&mut self, list: &str, at: usize) -> R<()> {
        let (_, line) = self.line(list, at)?;
        if self.empty_ones(&self.lists[list], Some(line))?.is_empty() {
            return self.onchange(Some(list));
        }
        self.sheet.changed.insert(list.to_owned());
        Ok(())
    }

    /// Write what was changed. The answer is the move.
    pub(crate) fn save(&self) -> R<i32> {
        let session = self.session;
        let values = self.values(&self.head, &self.sheet, For::Save)?;
        let address = address(self.head.model, self.id.is_none());
        let address = address.ok_or_else(|| wrong("it is not written here"))?;
        session.store.begin_request();
        match self.id {
            Some(id) => {
                if !values.map.is_empty() {
                    let values = Args::new().pos(Value::dict(values));
                    session.act_at(&self.record, address, values)?;
                }
                Ok(id)
            }
            None => {
                let values = Args::new().pos(Value::list(vec![Value::dict(values)]));
                let made = session.act_at(&self.record, address, values)?;
                let made = session.ids(&made)?;
                made.first()
                    .copied()
                    .ok_or_else(|| wrong("nothing was made"))
            }
        }
    }
}

fn env_of(records: &Value) -> R<Rc<ruff_python_polyfill::Env>> {
    match records {
        Value::Records(records) => Ok(Rc::clone(&records.env)),
        _ => Err(wrong("records")),
    }
}

/// Whether these records are those that a relation has: to choose them again, in whatever
/// order, changes nothing.
fn has_all(sheet: &Sheet, name: &str, value: &Held) -> bool {
    let set = |ids: &[i64]| ids.iter().copied().collect::<BTreeSet<_>>();
    match (sheet.held.get(name), value) {
        (Some(Held::Many(has, _)), Held::Many(given, _)) => set(has) == set(given),
        _ => false,
    }
}

/// A value that somebody gives: of a relation what was stored stays known.
fn put(sheet: &mut Sheet, name: &str, value: Held) {
    let value = match (value, sheet.held.get(name)) {
        (Held::Many(ids, _), Some(Held::Many(_, known))) => Held::Many(ids, known.clone()),
        (value, _) => value,
    };
    sheet.held.insert(name.to_owned(), value);
}

/// What a new record has of the fields that Odoo says nothing about. All of it is sent.
fn complete(sheet: &mut Sheet, level: &Level, lists: &BTreeMap<&'static str, Level>) {
    for of in &level.fields {
        let none = match &*of.kind {
            "one2many" if lists.contains_key(&*of.name) => Held::Lines(Vec::new(), Vec::new()),
            "one2many" | "many2many" => Held::Many(Vec::new(), Vec::new()),
            "integer" | "float" => Held::One(Value::Int(0)),
            _ => Held::One(Value::Bool(false)),
        };
        sheet.held.entry(of.name.clone()).or_insert(none);
        sheet.changed.insert(of.name.clone());
    }
}

/// What comes back with a page.
#[derive(Serialize, Deserialize)]
struct Kept {
    made: usize,
    sheet: Json,
}

impl Form<'_> {
    fn packed(&self, level: &Level, sheet: &Sheet) -> R<Json> {
        let mut held = serde_json::Map::new();
        for (name, of) in &sheet.held {
            let of = match of {
                Held::One(value) => encode(value)?,
                Held::Many(ids, known) => json!([ids, known]),
                Held::Lines(rows, known) => {
                    let list = &self.lists[&**name];
                    let mut all = Vec::new();
                    for (key, line) in rows {
                        let key = match key {
                            Key::Id(id) => json!(id),
                            Key::New(name) => json!(name),
                        };
                        all.push(json!([key, self.packed(list, line)?]));
                    }
                    json!([all, known])
                }
            };
            held.insert(name.clone(), of);
        }
        // What nobody has here is not in the fields, and the id is none of them.
        debug_assert!(held
            .keys()
            .all(|name| name == "id" || level.has(name).is_some()));
        Ok(json!([held, sheet.changed]))
    }

    fn unpacked(&self, level: &Level, packed: &Json) -> Option<Sheet> {
        let (held, changed) = (packed[0].as_object()?, packed[1].as_array()?);
        let ids = |of: &Json| {
            of.as_array()?
                .iter()
                .map(Json::as_i64)
                .collect::<Option<Vec<_>>>()
        };
        let mut sheet = Sheet::default();
        for (name, value) in held {
            if name == "id" {
                sheet
                    .held
                    .insert(name.clone(), Held::One(decode_json(value)));
                continue;
            }
            // A field that the user has not any more goes.
            let Some(of) = level.has(name) else { continue };
            let held = if self.is_several(level, of) {
                Held::Many(ids(&value[0])?, ids(&value[1])?)
            } else if of.kind == "one2many" {
                let list = self.lists.get(&**name)?;
                let mut rows = Vec::new();
                for row in value[0].as_array()? {
                    let key = match &row[0] {
                        Json::String(name) => Key::New(name.clone()),
                        id => Key::Id(id.as_i64()?),
                    };
                    rows.push((key, self.unpacked(list, &row[1])?));
                }
                Held::Lines(rows, ids(&value[1])?)
            } else {
                Held::One(decode_json(value))
            };
            sheet.held.insert(name.clone(), held);
        }
        let changed = changed.iter().filter_map(Json::as_str);
        sheet.changed = changed
            .filter(|name| level.has(name).is_some())
            .map(str::to_owned)
            .collect();
        Some(sheet)
    }

    /// What is held, for the page.
    fn state(&self) -> R<String> {
        let kept = Kept {
            made: self.made,
            sheet: self.packed(&self.head, &self.sheet)?,
        };
        serde_json::to_string(&kept).map_err(|e| wrong(&e.to_string()))
    }

    /// What the relation offers for a text, by id and name.
    fn matches(&self, of: &Asked<'_>, text: &str, limit: usize) -> R<Names> {
        let session = self.session;
        let mut args = Args::new().pos(Value::Int(of.domain.unwrap_or(-1)));
        args = args.pos(match of.line {
            Some((_, line)) => self.all(line)?,
            None => Value::None,
        });
        let args = args
            .pos(self.all(&self.sheet)?)
            .pos(self.context(&self.record)?);
        let domain = session.call(
            &session.records("ir.ui.view", &[]),
            &self.layout.domain,
            args,
        )?;
        let records = self.related(of, Vec::new())?;
        let asked = [
            &*of.named.comodel,
            text,
            &limit.to_string(),
            &format::repr(&domain),
            // What is found can depend on it, as taxes do on the fiscal position.
            &format::repr(&self.context(&records)?),
        ]
        .join("\n");
        if let Some(known) = self.known.borrow().get(&asked) {
            return Ok(Rc::clone(known));
        }
        let args = Args::new()
            .pos(Value::str(text))
            .pos(domain)
            .pos(Value::str("ilike"))
            .pos(Value::Int(i64::try_from(limit).unwrap_or(1)));
        let found = session.call(&records, "name_search", args)?;
        let mut all = Vec::new();
        for one in iter(&found)?.collect()? {
            let pair = iter(&one)?.collect()?;
            let [Value::Int(id), name] = &pair[..] else {
                return Err(wrong("what was found"));
            };
            all.push((*id, first_line(&read::text(name)?).to_owned()));
        }
        let all = Rc::new(all);
        self.known.borrow_mut().insert(asked, Rc::clone(&all));
        Ok(all)
    }

    /// Records of a relation, with what the view adds to the context for its field.
    fn related(&self, of: &Asked<'_>, ids: Vec<i64>) -> R<Value> {
        let records = Value::records(&of.named.comodel, ids, env_of(&self.record)?);
        let (list, line) = match of.line {
            Some((list, line)) => (list, self.all(line)?),
            None => ("", Value::None),
        };
        let level = match list {
            "" => Some(&self.head),
            list => self.lists.get(list),
        };
        let name = &*of.named.label.name;
        if !level
            .and_then(|level| level.has(name))
            .is_some_and(|has| has.context)
        {
            return Ok(records);
        }
        let more = self.context_of(list, name, &line, &self.record)?;
        self.session.with_context(&records, &more)
    }

    /// What one of a relation is called in this field.
    fn name_of(&self, asked: &Asked<'_>, id: i64) -> R<String> {
        let one = self.related(asked, vec![id])?;
        let name = ops::attr(&self.session.ctx, &one, "display_name")?;
        Ok(first_line(&match &name {
            Value::Str(_) | Value::Markup(_) => read::text(&name)?,
            _ => String::new(),
        })
        .to_owned())
    }

    /// What a field shows that nobody can change now.
    fn shown(&self, asked: &Asked<'_>) -> R<String> {
        let named = asked.named;
        let sheet = asked.line.map_or(&self.sheet, |(_, line)| line);
        let name = &*named.label.name;
        let value = match sheet.held.get(name) {
            Some(Held::Many(ids, _)) => {
                let names = ids.iter().map(|id| self.name_of(asked, *id));
                return Ok(names.collect::<R<Vec<_>>>()?.join(", "));
            }
            Some(Held::One(value)) => value,
            _ => return Ok(String::new()),
        };
        match (&*named.label.kind, value) {
            (_, Value::Bool(false) | Value::None) => Ok(String::new()),
            ("many2one", Value::Int(id)) => self.name_of(asked, *id),
            ("date", Value::Str(day)) => read::show_value(
                self.session,
                &Value::Date(ruff_python_polyfill::Date::parse(day)?),
                named,
                || Ok(Value::None),
            ),
            ("datetime", Value::Str(time)) => {
                let time = ruff_python_polyfill::DateTime::parse(time)?;
                read::show_value(self.session, &Value::DateTime(time.into()), named, || {
                    Ok(Value::None)
                })
            }
            ("html", value) => crate::wizard::html2plain(self.session, value),
            (_, value) => read::show_value(self.session, value, named, || {
                Ok(match sheet.one(&named.currency) {
                    Value::Int(id) => {
                        Value::records("res.currency", vec![id], env_of(&self.record)?)
                    }
                    _ => Value::None,
                })
            }),
        }
    }

    /// A time of UTC as the clock of the user shows it, which a browser asks for without
    /// the seconds, or the other way round, as Odoo stores it.
    fn clock(&self, time: &str, shown: bool) -> R<String> {
        let session = self.session;
        let env = Value::Env(env_of(&self.record)?);
        let zone = ops::attr(&session.ctx, &ops::attr(&session.ctx, &env, "user")?, "tz")?;
        let zone = match zone.truthy() {
            true => zone,
            false => Value::str("UTC"),
        };
        let (sql, of) = match shown {
            true => (
                "SELECT to_char((%s::timestamp AT TIME ZONE 'UTC') AT TIME ZONE %s, 'YYYY-MM-DD\"T\"HH24:MI')",
                [Value::str(time), zone],
            ),
            false => (
                "SELECT to_char((%s::timestamp AT TIME ZONE %s) AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS')",
                [Value::str(time), zone],
            ),
        };
        let rows = session.store.ask(sql, &Value::list(of.to_vec()))?;
        match rows.into_iter().flatten().next() {
            Some(Value::Str(time)) => Ok(time.to_string()),
            _ => Err(wrong(time)),
        }
    }

    /// How a field is changed.
    fn input(&self, asked: &Asked<'_>, needed: bool, offers: &mut Offers) -> R<Option<Input>> {
        let (sheet, named) = (
            asked.line.map_or(&self.sheet, |(_, line)| line),
            asked.named,
        );
        let name = &*named.label.name;
        let now = sheet.one(name);
        let said = || match &now {
            Value::None | Value::Bool(false) => String::new(),
            now => format::str(now),
        };
        Ok(Some(match &*named.label.kind {
            "char" => Input::Text(said()),
            "text" => Input::Note(said()),
            "html" => match plain_note(&said()) {
                Some(text) => Input::Note(text),
                // What has more than paragraphs would lose it.
                None => return Ok(None),
            },
            "integer" | "float" | "monetary" => {
                let said = match &now {
                    Value::None | Value::Bool(false) => "0".to_owned(),
                    now => format::str(now),
                };
                Input::Number(said.strip_suffix(".0").map_or(said.clone(), str::to_owned))
            }
            "date" => Input::Day(said()),
            "datetime" => Input::Moment(match said() {
                none if none.is_empty() => none,
                utc => self.clock(&utc, true)?,
            }),
            "boolean" => Input::Tick(now.truthy()),
            "selection" => {
                let is = |key: &str| matches!(&now, Value::Str(now) if **now == *key);
                let one = |(key, said): &(String, String)| (key.clone(), said.clone(), is(key));
                let mut all: Vec<_> = named.choices.iter().map(one).collect();
                if !needed || !now.truthy() {
                    all.insert(0, (String::new(), String::new(), !now.truthy()));
                }
                Input::One(all)
            }
            "many2one" => {
                let found = self.matches(asked, "", OFFERS)?;
                let now = match &now {
                    Value::Int(id) => Some(*id),
                    _ => None,
                };
                if found.len() > CHOICES {
                    let text = now.map_or(Ok(String::new()), |id| self.name_of(asked, id))?;
                    return Ok(Some(Input::Find(text, offers.of(&found))));
                }
                let mut all: Vec<_> = found.iter().cloned().collect();
                if let Some(id) = now.filter(|now| !all.iter().any(|(id, _)| id == now)) {
                    all.insert(0, (id, self.name_of(asked, id)?));
                }
                let one = |(id, name): (i64, String)| (id.to_string(), name, now == Some(id));
                let mut all: Vec<_> = all.into_iter().map(one).collect();
                if !needed || now.is_none() {
                    all.insert(0, (String::new(), String::new(), now.is_none()));
                }
                Input::One(all)
            }
            "many2many" => {
                let now = match sheet.held.get(name) {
                    Some(Held::Many(ids, _)) => &ids[..],
                    _ => &[],
                };
                let mut all: Vec<_> = self.matches(asked, "", OFFERS)?.iter().cloned().collect();
                for id in now {
                    if !all.iter().any(|(known, _)| known == id) {
                        all.push((*id, self.name_of(asked, *id)?));
                    }
                }
                let one = |(id, name): (i64, String)| (id.to_string(), name, now.contains(&id));
                Input::Some(all.into_iter().map(one).collect())
            }
            _ => return Ok(None),
        }))
    }

    /// A field on the page, if it stands there now.
    fn field(
        &self,
        of: &Stands,
        tests: &Tests,
        level: &Level,
        line: Option<(&str, &Sheet)>,
        may: bool,
        offers: &mut Offers,
    ) -> R<Option<Field>> {
        let Some(named) = level.named.get(&of.0) else {
            return Ok(None);
        };
        if tests.hold(&of.1)? || !self.is_in(&of.4)? {
            return Ok(None);
        }
        let needed = tests.hold(&of.3)?
            || level
                .has(&of.0)
                .is_some_and(|has| has.needed == Json::Bool(true));
        let asked = Asked {
            named,
            domain: of.6,
            line,
        };
        let input = match may && !tests.hold(&of.2)? && !named.readonly {
            true => self.input(&asked, needed, offers)?,
            false => None,
        };
        let text = match &input {
            None => self.shown(&asked)?,
            // What it would be if nobody says more.
            Some(_) => match &of.7 {
                Json::String(hint) => self.sheet.told(hint),
                _ => String::new(),
            },
        };
        Ok(Some(Field {
            name: of.0.clone(),
            caption: self.caption(of, tests, named)?,
            text,
            required: needed,
            input,
        }))
    }

    fn caption(&self, of: &Stands, tests: &Tests, named: &Named) -> R<String> {
        if let Some(text) = self.of_country(&of.0)? {
            return Ok(text);
        }
        for (hidden, said) in &of.5 {
            if !tests.hold(hidden)? {
                return Ok(self.said(said));
            }
        }
        Ok(named.label.text.clone())
    }

    /// What the country of the company calls a tax number, which `format.vat.label.mixin`
    /// writes over any caption that the view has.
    fn of_country(&self, name: &str) -> R<Option<String>> {
        if (self.layout.model.as_str(), name) != (crate::PARTNER, "vat") {
            return Ok(None);
        }
        let ctx = &self.session.ctx;
        let env = Value::Env(env_of(&self.record)?);
        let company = ops::attr(ctx, &env, "company")?;
        let country = ops::attr(ctx, &company, "country_id")?;
        let label = ops::attr(ctx, &country, "vat_label")?;
        Ok(match label.truthy() {
            true => Some(read::text(&label)?),
            false => None,
        })
    }

    fn said(&self, text: &str) -> String {
        let language = self.session.language();
        i18n::text(&self.layout.view, &language, text)
            .unwrap_or(text)
            .to_owned()
    }

    /// Read what the fields are called, before a page is made.
    fn name(&mut self) -> R<()> {
        let session = self.session;
        let name = |level: &mut Level, all: &mut dyn Iterator<Item = &'static Stands>| {
            if !level.named.is_empty() {
                return Ok(());
            }
            let names: BTreeSet<&str> = all
                .map(|of| &*of.0)
                .filter(|name| level.has(name).is_some())
                .collect();
            let names: Vec<&str> = names.into_iter().collect();
            let known = read::labels(session, level.model, &names)?;
            level.named = known
                .into_iter()
                .map(|of| (of.label.name.clone(), of))
                .collect();
            R::Ok(())
        };
        let layout = self.layout;
        let more = layout.more.iter().flat_map(|(.., all)| all);
        name(&mut self.head, &mut layout.head.iter().chain(more))?;
        for (name, (currency, own_digits)) in &layout.money {
            if let Some(named) = self.head.named.get_mut(name) {
                named.as_money(currency, *own_digits);
            }
        }
        for (list, level) in &mut self.lists {
            let of = &layout.lists[*list];
            name(level, &mut of.columns.iter().chain(&of.edits))?;
            for (name, (currency, own_digits)) in &layout.money {
                if let Some(named) = level.named.get_mut(name) {
                    named.as_money(currency, *own_digits);
                }
            }
        }
        Ok(())
    }

    /// What stands in the head, an address as the country of the company writes it.
    fn stand(&self) -> R<Vec<&'static Stands>> {
        let layout = self.layout;
        let mut all: Vec<_> = layout.head.iter().collect();
        let places: Vec<usize> = (0..all.len())
            .filter(|at| layout.address.contains(&all[*at].0))
            .collect();
        if places.is_empty() {
            return Ok(all);
        }
        let ctx = &self.session.ctx;
        let names = places.iter().map(|at| Value::str(&*all[*at].0)).collect();
        let class = class::named(ctx, "odoo_rs.lxml.Address")?;
        let address = call::call(ctx, &class, Args::new().pos(Value::list(names)))?;
        let address = Args::new().pos(address);
        let address = self
            .session
            .call(&self.record, "_view_get_address", address)?;
        let ordered = iter(&ops::attr(ctx, &address, "names")?)?.collect()?;
        for (at, name) in places.into_iter().zip(ordered) {
            let name = read::text(&name)?;
            let of = layout.head.iter().find(|of| of.0 == name);
            all[at] = of.ok_or_else(|| wrong(&name))?;
        }
        Ok(all)
    }

    /// What the page shows.
    pub(crate) fn page(&mut self) -> R<Page> {
        self.name()?;
        let layout = self.layout;
        let tests = self.tests(&self.head, None)?;
        let mut offers = Offers::default();
        let mut head = Vec::new();
        for of in self.stand()? {
            head.extend(self.field(of, &tests, &self.head, None, !self.fixed, &mut offers)?);
        }
        let (mut more, mut first) = (Vec::new(), None);
        for (at, (hidden, caption, all)) in layout.more.iter().enumerate() {
            if tests.hold(hidden)? {
                continue;
            }
            let mut fields = Vec::new();
            for of in all {
                fields.extend(self.field(
                    of,
                    &tests,
                    &self.head,
                    None,
                    !self.fixed,
                    &mut offers,
                )?);
            }
            if fields.is_empty() {
                continue;
            }
            let tab = (self.said(caption), fields);
            if at == 0 && layout.opens {
                first = Some(tab);
            } else {
                more.push(tab);
            }
        }
        let mut lists = Vec::new();
        for (name, level) in &self.lists {
            let of = &layout.lists[*name];
            if self.is_shown(name) && !tests.hold(&of.hidden)? && self.is_in(&of.groups)? {
                lists.push(self.list(name, level, &tests, &mut offers)?);
            }
        }
        let totals = match self.sheet.one("tax_totals").truthy() {
            true => lines::totals(self.session, &self.as_totals()?, false)?,
            false => Vec::new(),
        };
        let has_more = lists
            .iter()
            .any(|of| !of.adds.is_empty() && !layout.lists[&*of.name].aside(true).is_empty());
        Ok(Page {
            name: self.sheet.told("name"),
            head,
            lists,
            totals,
            more,
            first,
            offers: offers.lists.into_iter().map(|(_, names)| names).collect(),
            warning: self.warning.take(),
            state: self.state()?,
            wide: has_more.then_some(self.wide),
        })
    }

    /// What the amounts below the lines are made of.
    fn as_totals(&self) -> R<Value> {
        let mut all = Dict::default();
        for name in ["tax_totals", "invoice_payments_widget", "amount_residual"] {
            all.insert(Value::str(name), self.sheet.one(name))?;
        }
        let currency = match self.sheet.one("currency_id") {
            Value::Int(id) => vec![id],
            _ => Vec::new(),
        };
        let currency = Value::records("res.currency", currency, env_of(&self.record)?);
        all.insert(Value::str("currency_id"), currency)?;
        Ok(Value::dict(all))
    }

    fn list(&self, name: &str, level: &Level, tests: &Tests, offers: &mut Offers) -> R<Lines> {
        let list = &self.layout.lists[name];
        let may = !self.fixed && self.may_edit(name, tests)?;
        // A column is there for all lines or for none.
        let of_none = self.tests(
            level,
            Some(&Sheet {
                held: level
                    .fields
                    .iter()
                    .map(|of| &*of.name)
                    .chain(["id"])
                    .map(|name| (name.to_owned(), Held::One(Value::Bool(false))))
                    .collect(),
                changed: BTreeSet::new(),
            }),
        )?;
        let mut columns = Vec::new();
        let shown = list.columns(may).iter().enumerate();
        for (_, of) in shown.filter(|(at, _)| self.wide || !list.aside(may).contains(at)) {
            let Some(named) = level.named.get(&of.0) else {
                continue;
            };
            if !of_none.hold(&of.1)? && self.is_in(&of.4)? {
                let mut label = named.label.clone();
                label.text = self.caption(of, &of_none, named)?;
                columns.push((of, label));
            }
        }
        let mut rows = Vec::new();
        for (key, line) in self.sheet.lines(name) {
            let of_line = line.told("display_type");
            let kind = match &*of_line {
                "line_section" => Kind::Section,
                "line_subsection" => Kind::Subsection,
                "line_note" => Kind::Note,
                _ => Kind::Amounts,
            };
            let tests = self.tests(level, Some(line))?;
            let mut cells = Vec::new();
            for (of, label) in &columns {
                let none = match &of.7 {
                    Json::Array(kinds) => kinds.iter().any(|kind| *kind == of_line),
                    condition => tests.hold(condition)?,
                };
                if none || (kind != Kind::Amounts && of.0 != "name") {
                    cells.push(None);
                    continue;
                }
                let mut field = self.field(of, &tests, level, Some((name, line)), may, offers)?;
                if let Some(field) = &mut field {
                    field.caption.clone_from(&label.text);
                    // What is said of a line can have several.
                    if let (true, Some(Input::Text(said))) = (of.0 == "name", &field.input) {
                        field.input = Some(Input::Note(said.clone()));
                    }
                    field.name = format!("{name}.{}.{}", key.said(), of.0);
                }
                cells.push(field);
            }
            let at = match line.one("sequence") {
                Value::Int(at) => at,
                _ => i64::MAX,
            };
            rows.push((
                at,
                Row {
                    key: key.said(),
                    kind,
                    cells,
                },
            ));
        }
        if name != ENTRY {
            rows.sort_by_key(|(at, _)| *at);
        }
        let caption = self.head.named.get(name).map(|of| of.label.text.clone());
        let of_tab = list.caption.as_deref().map(|caption| self.said(caption));
        let caption = match of_tab.or(caption) {
            Some(caption) => caption,
            None => {
                let of = read::labels(self.session, self.head.model, &[name])?;
                of.into_iter()
                    .next()
                    .map(|of| of.label.text)
                    .unwrap_or_default()
            }
        };
        let add =
            |kind: &Option<String>| format!("add:{name}:{}", kind.as_deref().unwrap_or_default());
        let mut adds: Vec<_> = list
            .creates
            .iter()
            .map(|(said, kind)| (add(kind), self.said(said)))
            .collect();
        if adds.is_empty() {
            adds.push((add(&None), self.said("Add a line")));
        }
        Ok(Lines {
            name: name.to_owned(),
            caption,
            columns: columns.into_iter().map(|(_, label)| label).collect(),
            rows: rows.into_iter().map(|(_, row)| row).collect(),
            adds: if may { adds } else { Vec::new() },
        })
    }

    /// The form as a page that was sent had it.
    pub(crate) fn back(&mut self, state: &str) -> R<()> {
        let gone = || wrong("the page does not say what it held");
        let kept: Kept = serde_json::from_str(state).map_err(|_| gone())?;
        self.sheet = self.unpacked(&self.head, &kept.sheet).ok_or_else(gone)?;
        self.made = kept.made;
        Ok(())
    }

    /// Take over what somebody wrote into the fields of a page, one after the other. The
    /// answer is what of it is not clear.
    pub(crate) fn take(&mut self, sent: &BTreeMap<String, String>) -> R<Vec<Problem>> {
        // The page that was sent may have had all columns, and need not have them again.
        let wide = std::mem::replace(&mut self.wide, true);
        let page = self.page();
        self.wide = wide;
        let page = page?;
        let mut problems = Vec::new();
        let of_move = page
            .head
            .iter()
            .chain(page.first.iter().chain(&page.more).flat_map(|(_, all)| all));
        for field in of_move {
            if let Some(value) = self.read_field(field, None, sent, &mut problems)? {
                self.try_step(&Step::Set(field.name.clone(), value), field, &mut problems)?;
            }
        }
        for list in &page.lists {
            for row in &list.rows {
                for field in row.cells.iter().flatten() {
                    // A line can have gone since, by what was changed above it.
                    let at = self
                        .sheet
                        .lines(&list.name)
                        .iter()
                        .position(|(key, _)| key.said() == row.key);
                    let Some(at) = at else { continue };
                    let name = field.name.rsplit('.').next().unwrap_or_default();
                    let of = Some((&*list.name, at, name));
                    if let Some(value) = self.read_field(field, of, sent, &mut problems)? {
                        let step = Step::Line(list.name.clone(), at, name.to_owned(), value);
                        self.try_step(&step, field, &mut problems)?;
                    }
                }
            }
        }
        Ok(problems)
    }

    /// What was changed above can take the field away, which nobody has seen yet.
    fn try_step(&mut self, step: &Step, field: &Field, problems: &mut Vec<Problem>) -> R<()> {
        let may = match step {
            Step::Set(name, _) => self.offers(None, name)?,
            Step::Line(list, at, name, _) => {
                let (_, line) = self.line(list, *at)?;
                self.offers(Some((list, line)), name)?
            }
            _ => true,
        };
        if may {
            return self.step(step);
        }
        problems.push(Problem {
            name: field.name.clone(),
            caption: field.caption.clone(),
            why: Why::Wrong(String::new()),
        });
        Ok(())
    }

    /// What a field of the page was changed to, if it was.
    fn read_field(
        &self,
        field: &Field,
        of: Option<(&str, usize, &str)>,
        sent: &BTreeMap<String, String>,
        problems: &mut Vec<Problem>,
    ) -> R<Option<Json>> {
        let mut is = |why| {
            problems.push(Problem {
                name: field.name.clone(),
                caption: field.caption.clone(),
                why,
            });
            Ok(None)
        };
        let Some(Input::Find(now, _)) = &field.input else {
            if let Some(Input::Some(_)) = &field.input {
                // None of several is sent like none at all, so the page says that it has them.
                let has = sent.contains_key(&format!("{}.all", field.name));
                return Ok(if has { field.chosen(sent) } else { None });
            }
            // Nor is a box that is not ticked.
            if let Some(Input::Tick(_)) = &field.input {
                let value = sent.get(&field.name).map(String::as_str);
                return Ok(match sent.contains_key(&format!("{}.is", field.name)) {
                    true => field.changed(value).unwrap_or_default(),
                    false => None,
                });
            }
            return match field.changed(sent.get(&field.name).map(String::as_str)) {
                Ok(Some(Json::String(local))) if matches!(field.input, Some(Input::Moment(_))) => {
                    Ok(Some(self.clock(&local, false)?.into()))
                }
                Ok(value) => Ok(value),
                Err(_) => is(Why::Wrong(
                    sent.get(&field.name).cloned().unwrap_or_default(),
                )),
            };
        };
        // Of several with one name the page asked which.
        if let Some(id) = sent
            .get(&format!("{}.id", field.name))
            .filter(|id| !id.is_empty())
        {
            return match id.parse::<i64>() {
                Ok(id) => Ok(Some(id.into())),
                Err(_) => is(Why::Wrong(id.clone())),
            };
        }
        let Some(text) = sent
            .get(&field.name)
            .map(|text| text.trim())
            .filter(|text| text != now)
        else {
            return Ok(None);
        };
        if text.is_empty() {
            return Ok(Some(Json::Bool(false)));
        }
        let layout = self.layout;
        let of_move = self.tests(&self.head, None)?;
        let (level, line, stands): (_, _, Vec<&Stands>) = match of {
            None => {
                let more = layout.more.iter().flat_map(|(.., all)| all);
                (
                    &self.head,
                    None,
                    layout
                        .head
                        .iter()
                        .chain(more)
                        .filter(|of| of.0 == field.name)
                        .collect(),
                )
            }
            Some((list, at, name)) => {
                let (_, line) = self.line(list, at)?;
                let columns = layout.lists[list].columns(true).iter();
                (
                    &self.lists[list],
                    Some((list, line)),
                    columns.filter(|of| of.0 == name).collect(),
                )
            }
        };
        let tests = match line {
            Some((_, line)) => self.tests(level, Some(line))?,
            None => of_move,
        };
        for stands in stands {
            let Some(named) = level.named.get(&stands.0) else {
                continue;
            };
            if tests.hold(&stands.1)? || !self.is_in(&stands.4)? {
                continue;
            }
            let asked = Asked {
                named,
                domain: stands.6,
                line,
            };
            let found = self.matches(&asked, text, MATCHES)?;
            let same: Vec<_> = found.iter().filter(|(_, name)| name == text).collect();
            return match (&same[..], &found[..]) {
                ([(id, _)], _) | (_, [(id, _)]) => Ok(Some((*id).into())),
                (_, []) => is(Why::Unknown(text.to_owned())),
                (_, all) => is(Why::Several(
                    all.iter()
                        .map(|(id, name)| (id.to_string(), name.clone()))
                        .collect(),
                )),
            };
        }
        Ok(None)
    }

    /// Do what a button of the page says: `add:<list>:<kind>` or `drop:<list>:<line>`.
    pub(crate) fn press(&mut self, button: &str) -> R<()> {
        let parts: Vec<&str> = button.splitn(3, ':').collect();
        match parts[..] {
            ["add", list, kind] => {
                let kind = Some(kind.to_owned()).filter(|kind| !kind.is_empty());
                self.step(&Step::Add(list.to_owned(), kind))
            }
            ["drop", list, key] => {
                let at = self
                    .sheet
                    .lines(list)
                    .iter()
                    .position(|(known, _)| known.said() == key);
                match at {
                    Some(at) => self.step(&Step::Drop(list.to_owned(), at)),
                    None => Ok(()),
                }
            }
            _ => Ok(()),
        }
    }

    /// What has to be filled in before it can be written.
    pub(crate) fn missing(&mut self) -> R<Vec<Problem>> {
        self.name()?;
        let mut all = Vec::new();
        let problem = |level: &Level, name: &str, full: String| {
            let caption = level
                .named
                .get(name)
                .map_or(name.to_owned(), |of| of.label.text.clone());
            Problem {
                name: full,
                caption,
                why: Why::Missing,
            }
        };
        for name in self.empty_ones(&self.head, None)? {
            all.push(problem(&self.head, name, name.to_owned()));
        }
        for (list, level) in &self.lists {
            for (key, line) in self.sheet.lines(list) {
                for name in self.empty_ones(level, Some(line))? {
                    all.push(problem(
                        level,
                        name,
                        format!("{list}.{}.{name}", key.said()),
                    ));
                }
            }
        }
        Ok(all)
    }
}

/// What somebody does with a form.
#[derive(Debug, Clone, PartialEq)]
pub enum Fills {
    /// These steps, one after the other, and then to write it.
    Steps(Vec<Step>),
    /// Nothing yet: it opens.
    Opens,
    /// A page was sent, with the names of its fields.
    Sent(Sent),
}

/// A page of a form that was sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    pub state: String,
    pub fields: BTreeMap<String, String>,
    /// A button that adds a line or takes one away.
    pub button: Option<String>,
    /// Whether it is to be written.
    pub save: bool,
    /// Whether the page is to have all columns.
    pub wide: bool,
}

/// What a form came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Came {
    Written(i32),
    /// Nothing was written: this is to be looked at, with what is not clear yet.
    Shown(Box<Page>, Vec<Problem>),
}

/// A model whose form is filled in here.
#[must_use]
pub fn model(name: &str) -> Option<&'static str> {
    let all = [MOVE, PAYMENT, PARTNER, PRODUCT];
    all.into_iter().find(|known| *known == name)
}

/// The context of the form of a move of this type.
#[must_use]
pub fn of_type(kind: &str) -> Json {
    json!({ "default_move_type": kind })
}

/// What the form does at the end with a new record or with one that is there, `ON :: DO`.
#[must_use]
pub fn address(model: &str, is_new: bool) -> Option<u32> {
    behaviour::address(model, if is_new { "create" } else { "write" })
}

pub(crate) fn fill(
    session: &Session,
    model: &'static str,
    id: Option<i32>,
    context: &Json,
    fills: &Fills,
) -> R<Came> {
    let own;
    let context = match id {
        Some(id) if model == MOVE && context.is_null() => {
            let of = ops::attr(&session.ctx, &session.records(MOVE, &[id]), "move_type")?;
            own = of_type(&read::text(&of)?);
            &own
        }
        _ => context,
    };
    match fills {
        Fills::Steps(steps) => {
            let mut form = Form::open(session, model, id, context)?;
            for step in steps {
                form.step(step)?;
            }
            Ok(Came::Written(form.save()?))
        }
        Fills::Opens => {
            let mut form = Form::open(session, model, id, context)?;
            Ok(Came::Shown(Box::new(form.page()?), Vec::new()))
        }
        Fills::Sent(sent) => {
            let mut form = Form::empty(session, model, id, context)?;
            form.back(&sent.state)?;
            form.wide = sent.wide;
            let mut problems = form.take(&sent.fields)?;
            if let Some(button) = &sent.button {
                form.press(button)?;
            }
            if sent.save && problems.is_empty() {
                problems = form.missing()?;
                if problems.is_empty() && form.warning.is_none() {
                    return Ok(Came::Written(form.save()?));
                }
            }
            Ok(Came::Shown(Box::new(form.page()?), problems))
        }
    }
}

/// The form of a record as it is, which nobody changes there.
pub(crate) fn look(session: &Session, model: &'static str, id: i32) -> R<Page> {
    let mut form = Form::empty(session, model, Some(id), &Json::Null)?;
    form.fixed = true;
    form.load()?;
    form.page()
}

/// Open the form of a record, or of a new one of the company, and do in it what somebody
/// does. Without a `context` a move that is there has the one of its type. What is written is in the transaction, which is the caller's.
///
/// # Errors
///
/// What Odoo says, or what of it is not here.
pub fn on_page(
    tx: &mut postgres::Transaction<'_>,
    who: crate::Context,
    company: i32,
    (model, id): (&'static str, Option<i32>),
    context: Json,
    fills: Fills,
) -> crate::Done<Came> {
    let action = crate::Action::Form {
        model,
        ids: id.into_iter().collect(),
        company,
        context,
        fills,
    };
    let did = crate::did(tx, who, None, &action, |_, _| {})?;
    Ok(match (did.page, &did.ids[..]) {
        (Some((page, problems)), _) => Came::Shown(Box::new(page), problems),
        (None, [id, ..]) => Came::Written(*id),
        (None, []) => return Err(crate::ActionError::from(wrong("nothing was made"))),
    })
}

/// A relation whose records are wanted, on the move or on a line of a list.
struct Asked<'a> {
    named: &'a Named,
    domain: Option<i64>,
    line: Option<(&'a str, &'a Sheet)>,
}

/// The lists of names that a page has, each once.
#[derive(Default)]
struct Offers {
    lists: Vec<(Names, Vec<String>)>,
}

impl Offers {
    fn of(&mut self, all: &Names) -> usize {
        if let Some(at) = self
            .lists
            .iter()
            .position(|(known, _)| Rc::ptr_eq(known, all))
        {
            return at;
        }
        let names = all.iter().map(|(_, name)| name.clone()).collect();
        self.lists.push((Rc::clone(all), names));
        self.lists.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is written line by line is a note that stays as it is, and is read again.
    #[test]
    fn a_note_is_written_and_read_again() {
        for text in ["Net 30 days", "a & <b>\nsecond\u{a0}line", "a\n\nb"] {
            let Value::Str(html) = as_note(text).unwrap() else {
                panic!("{text:?}")
            };
            assert!(note::is_rendered(&html), "{html}");
            assert_eq!(plain_note(&html).as_deref(), Some(text));
        }
        assert!(!as_note(" \n").unwrap().truthy());
        // One with more than paragraphs is not offered as a text, which would lose it.
        for html in ["<h2>x</h2>", "<p><b>x</b></p>", "<ul><li>x</li></ul>", "x"] {
            assert_eq!(plain_note(html), None, "{html}");
        }
    }

    /// Every field that stands in the form is one that the client holds, and every
    /// condition is one of those that are compiled.
    #[test]
    fn the_layout_has_what_it_names() {
        const CODE: [&str; 4] = [
            include_str!("../../../harvest/views/account_move_form.py"),
            include_str!("../../../harvest/views/account_payment_form.py"),
            include_str!("../../../harvest/views/res_partner_form.py"),
            include_str!("../../../harvest/views/product_template_form.py"),
        ];
        for (layout, code) in layouts().unwrap().iter().zip(CODE) {
            has_what_it_names(layout, code);
        }
    }

    fn has_what_it_names(layout: &Layout, code: &str) {
        let conditions = |method: &str| {
            let from = code.split(&format!("def {method}(")).nth(1).unwrap();
            let all = from.split("        ]\n").next().unwrap();
            all.matches("            bool(").count() as u64
        };
        let domains = code.matches("        if number == ").count();
        let check = |fields: &[Has], all: &mut dyn Iterator<Item = &Stands>, count: u64| {
            let is = |of: &Json| of.as_u64().is_none_or(|at| at < count);
            for of in fields {
                assert!(is(&of.fixed) && is(&of.hidden) && is(&of.needed), "{of:?}");
            }
            for of in all {
                assert!(fields.iter().any(|has| has.name == of.0), "{of:?}");
                assert!(is(&of.1) && is(&of.2) && is(&of.3), "{of:?}");
                assert!(of.6.is_none_or(|at| usize::try_from(at).unwrap() < domains));
            }
        };
        let more = layout.more.iter().flat_map(|(.., all)| all);
        let mut stands = layout.head.iter().chain(more);
        check(&layout.fields, &mut stands, conditions(&layout.tests));
        for list in layout.lists.values() {
            check(
                &list.fields,
                &mut list.columns.iter().chain(&list.edits),
                conditions(&list.tests),
            );
        }
    }
}
