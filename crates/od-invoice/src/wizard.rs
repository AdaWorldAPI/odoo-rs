//! The windows that somebody fills in after a button: in which Odoo asks how a move is
//! paid, how it is reversed, and how an invoice is sent.
//!
//! What each says, when it shows what and which fields can be changed comes from
//! Odoo's view (`scripts/oracle/export_windows.py`). It is filled in as Odoo's web
//! client does it: the window opens with what `onchange` gives for nothing, somebody
//! changes a field, `onchange` says what follows, and at the end the wizard is made
//! with what the client would send and does what its button calls.
//!
//! Between two pages nothing is kept but the changes, one after the other
//! ([`Steps`]). They are made again on what Odoo says then, so nobody can send what
//! the window did not offer.

use std::collections::BTreeMap;
use std::rc::Rc;

use ruff_python_polyfill::{iter, ops, Args, Date, Dict, Exc, Value, R};
use serde_json::Value as Json;

use crate::read::{self, Named};
use crate::{decode_json, Given, Session, MOVE, REGISTER, REVERSAL, SENDING};

const SWITCH: &str = "installments_switch_amount";

/// A window that is known here.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Known {
    model: &'static str,
    /// What it says, in every language.
    said: &'static str,
    /// The method that says when it shows what.
    shows: &'static str,
    /// What its buttons do.
    does: &'static [&'static str],
}

const PAYMENT: Known = Known {
    model: REGISTER,
    said: include_str!("../../../harvest/views/account_payment_register.tsv"),
    shows: "_payment_window",
    does: &["action_create_payments"],
};
const CREDIT: Known = Known {
    model: REVERSAL,
    said: include_str!("../../../harvest/views/account_move_reversal.tsv"),
    shows: "_reversal_window",
    does: &["refund_moves", "modify_moves"],
};

const SEND: Known = Known {
    model: SENDING,
    said: include_str!("../../../harvest/views/account_move_send_wizard.tsv"),
    shows: "_sending_window",
    does: &["action_send_and_print"],
};
/// The boxes of how an invoice is sent.
const WAYS: &str = "sending_method_checkboxes";

/// The window of a model.
pub(crate) fn of(model: &str) -> Option<Known> {
    [PAYMENT, CREDIT, SEND]
        .into_iter()
        .find(|known| known.model == model)
}

/// What somebody changed, in this order.
pub type Steps = Vec<Given>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub title: String,
    pub entries: Vec<Entry>,
    /// What Odoo says about the last change.
    pub warning: Option<String>,
    /// What can be done with it now: the method of each button, and its caption.
    pub does: Vec<(String, String)>,
    /// The caption of the button that does nothing.
    pub cancel: String,
    /// Whether it sends an invoice where nobody takes anything away
    /// ([`Context::sends`](crate::Context::sends)): it makes the files, and that is all.
    pub only_makes: bool,
    /// The changes that led here.
    pub steps: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    Said(String),
    Field(Field),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub caption: String,
    /// What it shows.
    pub text: String,
    pub required: bool,
    /// How it is changed, if it can be.
    pub input: Option<Input>,
}

/// What a browser asks for a field with, and what the field has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Text(String),
    /// A text of several lines.
    Note(String),
    /// The name of a record, and the number of the list with what is offered.
    Find(String, usize),
    Number(String),
    Day(String),
    /// A time of the clock of the user, as a browser sends it.
    Moment(String),
    Tick(bool),
    /// One of these: what it sends, what it says and whether it is the one.
    One(Vec<(String, String, bool)>),
    /// Any of these, likewise, each with a box of its own.
    Some(Vec<(String, String, bool)>),
    /// A button that sends this.
    Press(String),
}

fn is_day(said: &str) -> bool {
    let parts: Vec<&str> = said.split('-').collect();
    let digits = |part: &&str| part.bytes().all(|b| b.is_ascii_digit());
    parts.iter().map(|part| part.len()).eq([4, 2, 2]) && parts.iter().all(digits)
}

/// A day and a time without seconds, or with them where the browser has some.
fn is_moment(said: &str) -> bool {
    let Some((day, time)) = said.split_once('T') else {
        return false;
    };
    let parts: Vec<&str> = time.split(':').collect();
    let below =
        |part: &&str, end: u8| part.len() == 2 && part.parse::<u8>().is_ok_and(|part| part < end);
    is_day(day)
        && Date::parse(day).is_ok()
        && matches!(parts.len(), 2 | 3)
        && below(&parts[0], 24)
        && parts[1..].iter().all(|part| below(part, 60))
}

/// What a browser sends for the value of a choice.
fn key(value: &Json) -> Option<String> {
    match value {
        Json::Bool(false) => Some(String::new()),
        Json::String(key) => Some(key.clone()),
        Json::Number(id) => Some(id.to_string()),
        _ => None,
    }
}

/// What of several boxes is ticked, in their order.
fn ticked(value: &Json) -> Option<Vec<String>> {
    value.as_array()?.iter().map(key).collect()
}

impl Input {
    /// Whether a browser could have sent this value from here.
    fn offers(&self, value: &Json) -> bool {
        let none = value.as_bool() == Some(false);
        match self {
            Self::Text(_) | Self::Note(_) => value.is_string() || none,
            Self::Find(..) => value.is_i64() || none,
            Self::Number(_) => value.is_number(),
            Self::Day(_) => none || value.as_str().is_some_and(is_day),
            Self::Moment(_) => none || value.as_str().is_some_and(is_moment),
            Self::Tick(_) => value.is_boolean(),
            Self::One(all) => {
                key(value).is_some_and(|sent| all.iter().any(|(known, ..)| *known == sent))
            }
            Self::Some(all) => ticked(value).is_some_and(|sent| {
                let known = |sent: &String| all.iter().any(|(known, ..)| known == sent);
                sent.iter().all(known)
            }),
            Self::Press(amount) => {
                let amount = amount.parse::<f64>().ok();
                amount.is_some() && value.as_f64() == amount
            }
        }
    }

    /// Whether this is the value now.
    fn has(&self, value: &Json) -> bool {
        match self {
            Self::Text(now) | Self::Note(now) | Self::Day(now) | Self::Moment(now) => {
                key(value).as_ref() == Some(now)
            }
            Self::Number(now) => {
                let now = now.parse::<f64>().ok();
                now.is_some() && value.as_f64() == now
            }
            Self::Tick(now) => value.as_bool() == Some(*now),
            Self::One(all) => {
                let now = all.iter().find(|(.., now)| *now).map(|(known, ..)| known);
                now.is_some() && key(value).as_ref() == now
            }
            Self::Some(all) => {
                let now = all.iter().filter(|(.., now)| *now);
                ticked(value).is_some_and(|sent| now.map(|(known, ..)| known).eq(&sent))
            }
            Self::Press(_) | Self::Find(..) => false,
        }
    }
}

impl Field {
    /// What `sent` says of this field, if that is another value than it has: a form
    /// sends nothing of a box that is not ticked.
    pub(crate) fn changed(&self, sent: Option<&str>) -> Result<Option<Json>, String> {
        let wrong = || format!("{}: {}", self.caption, sent.unwrap_or_default());
        let Some(input) = &self.input else {
            return Ok(None);
        };
        Ok(match (input, sent) {
            (Input::Tick(now), sent) => (*now != sent.is_some()).then(|| sent.is_some().into()),
            (Input::Press(value), Some(_)) => {
                Some(value.parse::<f64>().map_err(|_| wrong())?.into())
            }
            (_, None) => None,
            // A browser breaks lines in its own way.
            (Input::Note(now), Some(sent)) if *now == sent.replace("\r\n", "\n") => None,
            (Input::Note(_), Some(sent)) => Some(sent.replace("\r\n", "\n").into()),
            (Input::Text(now), Some(sent)) => (now != sent).then(|| match sent {
                "" => Json::Bool(false),
                sent => sent.into(),
            }),
            (Input::Number(now), Some(sent)) => {
                // Some write a comma.
                let number = |of: &str| of.trim().replace(',', ".").parse::<f64>().ok();
                let new = number(sent)
                    .filter(|new| new.is_finite())
                    .ok_or_else(wrong)?;
                (number(now) != Some(new)).then(|| new.into())
            }
            (Input::Day(now), Some(sent)) => match sent {
                sent if sent == now => None,
                "" => Some(Json::Bool(false)),
                sent if is_day(sent) => Some(sent.into()),
                _ => return Err(wrong()),
            },
            (Input::Moment(now), Some(sent)) => match sent {
                sent if sent == now => None,
                "" => Some(Json::Bool(false)),
                sent if is_moment(sent) => Some(sent.into()),
                _ => return Err(wrong()),
            },
            (Input::One(all), Some(sent)) => {
                let (key, _, now) = all.iter().find(|(key, ..)| key == sent).ok_or_else(wrong)?;
                (!now).then(|| match key.parse::<i64>() {
                    Ok(id) => id.into(),
                    Err(_) if key.is_empty() => Json::Bool(false),
                    Err(_) => key.as_str().into(),
                })
            }
            // Each of its boxes is sent by a name of its own.
            (Input::Some(_) | Input::Find(..), Some(_)) => return Err(wrong()),
        })
    }

    /// The name that the box of one of several is sent by.
    #[must_use]
    pub fn box_of(&self, key: &str) -> String {
        format!("{}.{key}", self.name)
    }

    /// What is ticked of several boxes, if that is not what was.
    pub(crate) fn chosen(&self, sent: &BTreeMap<String, String>) -> Option<Json> {
        let Some(Input::Some(all)) = &self.input else {
            return None;
        };
        let is = |key: &str| sent.contains_key(&self.box_of(key));
        if all.iter().all(|(key, _, now)| is(key) == *now) {
            return None;
        }
        let of = |key: &String| match key.parse::<i64>() {
            Ok(id) => id.into(),
            Err(_) => key.as_str().into(),
        };
        let all = all.iter().filter(|(key, ..)| is(key));
        Some(Json::Array(all.map(|(key, ..)| of(key)).collect()))
    }
}

impl Window {
    fn inputs(&self) -> impl Iterator<Item = (&str, &Input)> {
        self.entries.iter().filter_map(|entry| match entry {
            // What is pressed changes the amount.
            Entry::Field(field) => match &field.input {
                Some(input @ Input::Press(_)) => Some(("amount", input)),
                input => input.as_ref().map(|input| (&*field.name, input)),
            },
            Entry::Said(_) => None,
        })
    }

    /// Whether somebody can make this change here.
    fn offers(&self, name: &str, value: &Json) -> bool {
        self.inputs()
            .any(|(known, input)| known == name && input.offers(value))
    }

    /// Whether the field has this value here.
    #[must_use]
    pub fn has(&self, name: &str, value: &Json) -> bool {
        self.inputs()
            .any(|(known, input)| known == name && input.has(value))
    }

    /// Whether it has the button of this method now.
    #[must_use]
    pub fn can(&self, method: &str) -> bool {
        self.does.iter().any(|(known, _)| known == method)
    }

    /// Whether these are the changes that led here.
    #[must_use]
    pub fn has_steps(&self, steps: &Steps) -> bool {
        serde_json::from_str::<Steps>(&self.steps).is_ok_and(|known| known == *steps)
    }

    /// What a form that was sent changes, with what led to it. A field is sent by its
    /// name.
    ///
    /// # Errors
    ///
    /// What the field that has something impossible is called.
    pub fn changes(&self, sent: &BTreeMap<String, String>) -> Result<Steps, String> {
        let mut steps: Steps = serde_json::from_str(&self.steps).map_err(|e| e.to_string())?;
        for entry in &self.entries {
            let Entry::Field(field) = entry else { continue };
            let value = match field.input {
                Some(Input::Some(_)) => field.chosen(sent),
                _ => field.changed(sent.get(&field.name).map(String::as_str))?,
            };
            // What is pressed changes the amount.
            let name = match field.input {
                Some(Input::Press(_)) => "amount",
                _ => &field.name,
            };
            if let Some(value) = value {
                steps.push(vec![(name.to_owned(), value)]);
            }
        }
        Ok(steps)
    }
}

fn wrong(what: &str) -> Exc {
    Exc::type_error(format!("a window: {what}"))
}

/// A row of the table, by the language that it is for.
fn row(of: Known, language: &str) -> R<Json> {
    let mut rows = of
        .said
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1);
    let is = |all: &str| all.split(',').any(|known| known == language);
    let found = rows.find_map(|line| line.split_once('\t').filter(|(all, _)| is(all)));
    let (_, window) = found.ok_or_else(|| wrong("no language"))?;
    serde_json::from_str(window).map_err(|e| wrong(&e.to_string()))
}

fn list(of: &Json) -> R<&Vec<Json>> {
    of.as_array().ok_or_else(|| wrong("a list"))
}

fn names(of: &Json) -> R<Vec<&str>> {
    let all = list(of)?.iter().map(Json::as_str);
    all.map(|name| name.ok_or_else(|| wrong("a name")))
        .collect()
}

fn is_of_several(field: &Named) -> bool {
    matches!(&*field.label.kind, "one2many" | "many2many")
}

/// The wizard as the web client has it.
struct Form<'a> {
    known: Known,
    session: &'a Session,
    /// No record, in the context of the window.
    model: Value,
    fields: BTreeMap<&'a str, Named>,
    spec: Value,
    /// What each field has: of a relation the ids.
    held: Dict,
    warning: Option<String>,
}

impl<'a> Form<'a> {
    fn open(known: Known, session: &'a Session, contexts: &[Value], names: &[&'a str]) -> R<Self> {
        let mut model = session.records(known.model, &[]);
        for context in contexts {
            model = session.with_context(&model, context)?;
        }
        let fields = names
            .iter()
            .copied()
            .zip(read::labels(session, known.model, names)?);
        let fields: BTreeMap<_, _> = fields.collect();
        let mut spec = Dict::default();
        for name in names {
            let mut of = Dict::default();
            if fields[name].label.kind == "many2one" {
                let mut shown = Dict::default();
                shown.insert(Value::str("display_name"), Value::dict(Dict::default()))?;
                of.insert(Value::str("fields"), Value::dict(shown))?;
            }
            spec.insert(Value::str(*name), Value::dict(of))?;
        }
        let mut form = Self {
            known,
            session,
            model,
            fields,
            spec: Value::dict(spec),
            held: Dict::default(),
            warning: None,
        };
        form.follow(Dict::default(), Vec::new())?;
        Ok(form)
    }

    /// Somebody changed these fields.
    fn change(&mut self, step: &Given) -> R<()> {
        for (name, value) in step {
            let field = self.fields.get(name.as_str());
            let field = field.ok_or_else(|| wrong(&format!("it has no {name}")))?;
            let value = match &*field.label.kind {
                "json" => self.boxes(name, value)?,
                _ => decode_json(value),
            };
            self.held.insert(Value::str(name.as_str()), value)?;
        }
        let changed = step.iter().map(|(name, _)| Value::str(name.as_str()));
        self.follow(self.sent(|_| true)?, changed.collect())
    }

    /// The boxes of a field with these ticked, and what else Odoo has of each.
    fn boxes(&self, name: &str, ticked: &Json) -> R {
        let ticked = self::ticked(ticked).ok_or_else(|| wrong("what is ticked"))?;
        let mut all = Dict::default();
        if let Value::Dict(now) = self.of(name) {
            for (key, of) in &now.borrow().map {
                let mut one = Dict::default();
                ops::update(&mut one, of)?;
                let is = matches!(&key.0, Value::Str(key) if ticked.iter().any(|t| **t == **key));
                one.insert(Value::str("checked"), Value::Bool(is))?;
                all.insert(key.0.clone(), Value::dict(one))?;
            }
        }
        Ok(Value::dict(all))
    }

    /// Nobody takes anything away from here: untick each way, as somebody would.
    fn sends_nothing(&mut self) -> R<()> {
        if !self.input_of_boxes(WAYS)?.iter().any(|(.., now)| *now) {
            return Ok(());
        }
        self.change(&vec![(WAYS.to_owned(), Json::Array(Vec::new()))])
    }

    fn input_of_boxes(&self, name: &str) -> R<Vec<(String, String, bool)>> {
        let Value::Dict(all) = self.of(name) else {
            return Ok(Vec::new());
        };
        let one = |(key, of): (&ruff_python_polyfill::Key, &Value)| {
            let part = |name: &str| of.with_dict(|of| of.get(&Value::str(name)).cloned());
            let label = part("label").map_or(Ok(String::new()), |label| read::text(&label))?;
            let now = part("checked").is_some_and(|now| now.truthy());
            Ok((read::text(&key.0)?, label, now))
        };
        let all = all.borrow();
        all.map.iter().map(one).collect()
    }

    /// Whom a mail can go to: whom it goes to now, and whom the customer has.
    fn recipients(&self, field: &Named) -> R<Vec<(String, String, bool)>> {
        let session = self.session;
        let all = session.records(&field.comodel, &[]);
        let mut shown = Dict::default();
        shown.insert(Value::str("show_email"), Value::Bool(true))?;
        let all = session.with_context(&all, &Value::dict(shown))?;
        let now = match self.of(&field.label.name) {
            Value::None | Value::Bool(false) => Vec::new(),
            now => iter(&now)?.collect()?,
        };
        let move_ = Args::new().pos(self.of("move_id"));
        let move_ = ops::call_method(&session.ctx, &session.records(MOVE, &[]), "browse", move_)?;
        let customer = ops::attr(&session.ctx, &move_, "commercial_partner_id")?;
        let is = |field: &str, how: &str, of: Value| {
            Value::tuple(vec![Value::str(field), Value::str(how), of])
        };
        let of_customer = vec![
            is("id", "child_of", ops::attr(&session.ctx, &customer, "id")?),
            is("email", "!=", Value::Bool(false)),
        ];
        let found = Args::new().pos(Value::list(of_customer));
        let found = session.call(&all, "search", found)?;
        let mut ids = now.clone();
        if let Value::Records(found) = &found {
            let more = found.ids.iter().map(|id| Value::Int(*id));
            ids.extend(more.filter(|id| !now.iter().any(|now| now.py_eq(id))));
        }
        let one = |id: Value| {
            let one = Args::new().pos(id.clone());
            let one = ops::call_method(&session.ctx, &all, "browse", one)?;
            let said = read::text(&ops::attr(&session.ctx, &one, "display_name")?)?;
            let is = now.iter().any(|now| now.py_eq(&id));
            Ok((ruff_python_polyfill::format::str(&id), said, is))
        };
        ids.into_iter().map(one).collect()
    }

    /// What the client sends of the fields that `which` says.
    fn sent(&self, which: impl Fn(&str) -> bool) -> R<Dict> {
        let mut all = Dict::default();
        for (name, value) in &self.held.map {
            let Value::Str(name) = &name.0 else { continue };
            if !which(name) {
                continue;
            }
            let value = match self.fields.get(&**name).filter(|of| is_of_several(of)) {
                Some(_) => {
                    let link = |id| Value::list(vec![Value::Int(4), id]);
                    Value::list(iter(value)?.collect()?.into_iter().map(link).collect())
                }
                None => value.clone(),
            };
            all.insert(Value::Str(Rc::clone(name)), value)?;
        }
        Ok(all)
    }

    /// Ask what follows, and take it over.
    fn follow(&mut self, values: Dict, changed: Vec<Value>) -> R<()> {
        let asked = Args::new()
            .pos(Value::dict(values))
            .pos(Value::list(changed))
            .pos(self.spec.clone());
        let given = self.session.call(&self.model, "onchange", asked)?;
        let part = |of: &Value, name: &str| match of {
            Value::Dict(of) => of.borrow().get(&Value::str(name)).cloned(),
            _ => None,
        };
        let warning = part(&given, "warning");
        let said = warning.and_then(|warning| part(&warning, "message"));
        self.warning = said.as_ref().map(read::text).transpose()?;
        let Some(Value::Dict(new)) = part(&given, "value") else {
            return Ok(());
        };
        for (name, value) in &new.borrow().map {
            let Value::Str(field) = &name.0 else { continue };
            let several = self.fields.get(&**field).is_some_and(is_of_several);
            let value = match several {
                true => self.linked(&name.0, value)?,
                // A record comes with its name.
                false => part(value, "id").unwrap_or_else(|| value.clone()),
            };
            self.held.insert(name.0.clone(), value)?;
        }
        Ok(())
    }

    /// The ids of a relation after these commands.
    fn linked(&self, name: &Value, commands: &Value) -> R {
        let mut ids = match self.held.get(name) {
            Some(ids) if !ids.is_none() => iter(ids)?.collect()?,
            _ => Vec::new(),
        };
        for command in iter(commands)?.collect()? {
            let parts = iter(&command)?.collect()?;
            let [what, id, ..] = &parts[..] else {
                return Err(wrong("a command"));
            };
            let is = |number| what.py_eq(&Value::Int(number));
            if is(4) {
                ids.push(id.clone());
            } else if is(2) || is(3) {
                ids.retain(|known| !known.py_eq(id));
            } else if is(5) {
                ids.clear();
            } else {
                return Err(wrong("another command"));
            }
        }
        Ok(Value::list(ids))
    }

    /// The wizard with what the form has, which is not stored.
    fn record(&self) -> R {
        let all = Args::new().pos(Value::dict(self.sent(|_| true)?));
        self.session.call(&self.model, "new", all)
    }

    fn of(&self, name: &str) -> Value {
        self.held
            .get(&Value::str(name))
            .cloned()
            .unwrap_or(Value::None)
    }

    /// The records of a relation, by id and name, of which one can be chosen, or none
    /// where it is not `required`.
    fn choices(&self, field: &Named, required: bool) -> R<Vec<(String, String, bool)>> {
        let session = self.session;
        let within = |ids: &Value| {
            let is = [Value::str("id"), Value::str("in"), ids.clone()];
            Value::list(vec![Value::tuple(is.to_vec())])
        };
        let name = &*field.label.name;
        let model = session.records(&field.comodel, &[]);
        let domain = match name {
            "journal_id" => within(&self.of("available_journal_ids")),
            "payment_method_line_id" => within(&self.of("available_payment_method_line_ids")),
            "pdf_report_id" => within(&self.of("available_pdf_report_ids")),
            "partner_bank_id" => within(&self.of("available_partner_bank_ids")),
            "currency_id" => Value::list(Vec::new()),
            "writeoff_account_id" => {
                let company = session.records("res.company", &[]);
                let company = ops::call_method(
                    &session.ctx,
                    &company,
                    "browse",
                    Args::new().pos(self.of("company_id")),
                )?;
                session.call(&model, "_check_company_domain", Args::new().pos(company))?
            }
            _ => return Err(Exc::not_lowered(format!("what {name} can be"))),
        };
        let found = session.call(&model, "search", Args::new().pos(domain))?;
        let Value::Records(found) = &found else {
            return Err(wrong("records"));
        };
        let now = self.of(name);
        let one = |id: &i64| {
            let one = Value::records(&found.model, vec![*id], Rc::clone(&found.env));
            let said = read::text(&ops::attr(&session.ctx, &one, "display_name")?)?;
            Ok((id.to_string(), said, now.py_eq(&Value::Int(*id))))
        };
        let mut all = found.ids.iter().map(one).collect::<R<Vec<_>>>()?;
        if !required || !now.truthy() {
            all.insert(0, (String::new(), String::new(), !now.truthy()));
        }
        Ok(all)
    }

    fn input(&self, field: &Named, required: bool) -> R<Input> {
        let now = self.of(&field.label.name);
        let said = || match &now {
            Value::None | Value::Bool(false) => String::new(),
            now => ruff_python_polyfill::format::str(now),
        };
        Ok(match &*field.label.kind {
            "char" => Input::Text(said()),
            "monetary" | "float" => Input::Number(said()),
            "date" => Input::Day(said()),
            "boolean" => Input::Tick(now.truthy()),
            "many2one" => Input::One(self.choices(field, required)?),
            "selection" => {
                let one = |(key, said): &(String, String)| {
                    let is = matches!(&now, Value::Str(now) if **now == **key);
                    (key.clone(), said.clone(), is)
                };
                Input::One(field.choices.iter().map(one).collect())
            }
            "json" => Input::Some(self.input_of_boxes(&field.label.name)?),
            "many2many" if &*field.label.name == "mail_partner_ids" => {
                Input::Some(self.recipients(field)?)
            }
            kind => return Err(Exc::not_lowered(format!("a field of the kind {kind}"))),
        })
    }

    /// What the window shows, and what the client keeps back when it makes the
    /// wizard: what nobody can change is Odoo's to compute, unless the view says
    /// otherwise.
    fn shown(&self, window: &Json) -> R<(Window, Vec<String>)> {
        let session = self.session;
        let record = self.record()?;
        let views = session.records("ir.ui.view", &[]);
        let given = session.call(&views, self.known.shows, Args::new().pos(record.clone()))?;
        let given = iter(&given)?.collect()?;
        // Nothing is no condition, and `true` one that always holds.
        let holds = |of: &Json| match of {
            Json::Null => Ok(false),
            Json::Bool(always) => Ok(*always),
            of => {
                let at = of.as_u64().and_then(|at| usize::try_from(at).ok());
                let given = at.and_then(|at| given.get(at)).map(Value::truthy);
                given.ok_or_else(|| wrong("no such condition"))
            }
        };
        let say = |of: &Json| {
            of.as_str()
                .map(str::to_owned)
                .ok_or_else(|| wrong("a text"))
        };
        let field = |of: &Json| {
            let name = of.as_str().unwrap_or_default();
            self.fields.get(name).ok_or_else(|| wrong("no such field"))
        };

        let mut entries = Vec::new();
        let mut back: Vec<String> = Vec::new();
        for entry in list(&window[0])? {
            let hidden = holds(&entry[1])?;
            if entry[0] == "said" {
                if hidden {
                    continue;
                }
                let mut said = Vec::new();
                for part in list(&entry[2])? {
                    said.push(match part[0] == "value" {
                        true => read::show(session, &record, field(&part[1])?)?,
                        false => say(&part[1])?,
                    });
                }
                entries.push(Entry::Said(said.join(" ").replace(" .", ".")));
                continue;
            }
            let of = field(&entry[2])?;
            let name = &of.label.name;
            let fixed = of.readonly || holds(&entry[4])?;
            if fixed {
                back.push(name.clone());
            }
            let mut may = !hidden;
            if let Some(group) = entry[6].as_str().filter(|_| may) {
                let user = ops::attr(&session.ctx, &session.records("res.users", &[]), "env")?;
                let user = ops::attr(&session.ctx, &user, "user")?;
                may = session
                    .call(&user, "has_group", Args::new().pos(Value::str(group)))?
                    .truthy();
            }
            if !may || (*name == WAYS && !session.sends) {
                continue;
            }
            let caption = match &entry[3] {
                // What stands there says itself what it is, and Odoo has no caption for it.
                Json::Null if name == "body" || name.ends_with("_checkboxes") => String::new(),
                Json::Null => of.label.text.clone(),
                caption => say(caption)?,
            };
            let required = holds(&entry[5])?;
            let (text, input) = match (&**name, fixed) {
                ("installments_switch_html", _) => {
                    let html = read::text(&self.of(name))?;
                    (plain(&html), Some(Input::Press(amount(&self.of(SWITCH)))))
                }
                // Warnings, each with what it leads to, which is not here.
                ("actionable_errors" | "alerts", _) => {
                    entries.extend(messages(&self.of(name))?.into_iter().map(Entry::Said));
                    continue;
                }
                // A picture.
                ("qr_code", _) => continue,
                // The text of the mail, which is read here, and what goes with it.
                ("body", _) => (html2plain(session, &self.of(name))?, None),
                ("mail_attachments_widget", _) => (files(&self.of(name))?, None),
                (_, true) => (read::show(session, &record, of)?, None),
                (_, false) => (String::new(), Some(self.input(of, required)?)),
            };
            entries.push(Entry::Field(Field {
                name: name.clone(),
                caption,
                text,
                required,
                input,
            }));
        }
        for (name, field) in &self.fields {
            if field.readonly && !back.iter().any(|known| known == name) {
                back.push((*name).to_owned());
            }
        }
        let mut does = Vec::new();
        for of in list(&window[1])? {
            if !holds(&of[0])? {
                does.push((say(&of[1])?, say(&of[2])?));
            }
        }
        let window = Window {
            title: String::new(),
            entries,
            warning: self.warning.clone(),
            does,
            cancel: say(&window[2])?,
            only_makes: self.known.model == SENDING && !session.sends,
            steps: String::new(),
        };
        Ok((window, back))
    }
}

/// What a text with markup says.
pub(crate) fn html2plain(session: &Session, html: &Value) -> R<String> {
    if !html.truthy() {
        return Ok(String::new());
    }
    let said = Args::new().pos(html.clone());
    read::text(&od_generated::odoo_tools_mail__html2plaintext(
        &session.ctx,
        said,
    )?)
}

/// The names of the files of a mail, of which some are only made when it is sent.
fn files(of: &Value) -> R<String> {
    let Value::List(all) = of else {
        return Ok(String::new());
    };
    let name = |file: &Value| {
        let name = file.with_dict(|file| file.get(&Value::str("name")).cloned());
        read::text(&name.ok_or_else(|| wrong("a file without a name"))?)
    };
    let names = all.borrow().iter().map(name).collect::<R<Vec<_>>>()?;
    Ok(names.join(", "))
}

/// What warnings say, as Odoo has them: by a name of their own.
fn messages(of: &Value) -> R<Vec<String>> {
    let Value::Dict(all) = of else {
        return Ok(Vec::new());
    };
    let all = all.borrow();
    let one = |warning: &Value| match warning {
        Value::Dict(warning) => {
            let said = warning.borrow().get(&Value::str("message")).cloned();
            read::text(&said.ok_or_else(|| wrong("a warning without a text"))?)
        }
        _ => Err(wrong("a warning")),
    };
    all.map.values().map(one).collect()
}

fn amount(of: &Value) -> String {
    ruff_python_polyfill::format::str(of)
}

/// The text of a hint, in which only a line break and what is pressed are marked.
fn plain(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some((before, tag)) = rest.split_once('<') {
        out.push_str(before);
        let Some((name, after)) = tag.split_once('>') else {
            break;
        };
        if name == "br" {
            out.push(' ');
        }
        rest = after;
    }
    out.push_str(rest);
    for (written, of) in [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&nbsp;", "\u{a0}"),
        ("&amp;", "&"),
    ] {
        out = out.replace(written, of);
    }
    out
}

/// Open the window in these contexts, the later ones going before, and make the changes
/// in it. With `does`, the method of one of its buttons, the wizard is made and does that
/// then, and the answer is what that opens.
pub(crate) fn fill(
    session: &Session,
    known: Known,
    contexts: &[Value],
    steps: &Steps,
    does: Option<&str>,
) -> R<(Window, Option<Value>)> {
    let fields = row(known, "*")?;
    let (names, kept) = (names(&fields[0])?, names(&fields[1])?);
    let window = row(known, &session.language()).or_else(|_| row(known, "en_US"))?;
    let mut form = Form::open(known, session, contexts, &names)?;
    if known.model == SENDING && !session.sends {
        form.sends_nothing()?;
    }
    for step in steps {
        // Only what can be changed then, and only to what was offered.
        let (now, _) = form.shown(&window)?;
        let refused = step.iter().find(|(name, value)| !now.offers(name, value));
        if let Some((name, value)) = refused {
            return Err(wrong(&format!("{name} cannot be {value} now")));
        }
        form.change(step)?;
    }
    let (mut window, back) = form.shown(&window)?;
    window.steps = serde_json::to_string(steps).map_err(|e| wrong(&e.to_string()))?;
    let Some(does) = does else {
        return Ok((window, None));
    };
    let method = known.does.iter().find(|method| **method == does);
    let method = method.filter(|method| window.can(method));
    let method = method.ok_or_else(|| wrong(&format!("it has no {does} now")))?;
    let sends = |name: &str| kept.contains(&name) || !back.iter().any(|known| known == name);
    let values = Args::new().pos(Value::dict(form.sent(sends)?));
    let wizard = session.call(&form.model, "create", values)?;
    let opens = session.call(&wizard, method, Args::new())?;
    Ok((window, Some(opens)))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn field(name: &str, input: Input) -> Entry {
        Entry::Field(Field {
            name: name.to_owned(),
            caption: name.to_uppercase(),
            text: String::new(),
            required: false,
            input: Some(input),
        })
    }

    fn window() -> Window {
        let one = |key: &str, now| (key.to_owned(), key.to_owned(), now);
        Window {
            title: String::new(),
            entries: vec![
                Entry::Said("Only to read".to_owned()),
                field(
                    "journal_id",
                    Input::One(vec![one("7", true), one("8", false)]),
                ),
                field("group_payment", Input::Tick(true)),
                field("amount", Input::Number("119.0".to_owned())),
                field("payment_date", Input::Day("2026-12-30".to_owned())),
                field("communication", Input::Text("INV/1".to_owned())),
                field("installments_switch_html", Input::Press("50.5".to_owned())),
            ],
            warning: None,
            does: vec![("pay".to_owned(), "Pay".to_owned())],
            cancel: String::new(),
            only_makes: false,
            steps: r#"[[["journal_id",7]]]"#.to_owned(),
        }
    }

    /// What the page of [`window`] sends, with these other values.
    fn sent(other: &[(&str, &str)]) -> BTreeMap<String, String> {
        let page = [
            ("journal_id", "7"),
            ("group_payment", "on"),
            ("amount", "119.0"),
            ("payment_date", "2026-12-30"),
            ("communication", "INV/1"),
        ];
        let all = page.iter().chain(other);
        all.map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn only_what_is_another_value_is_a_change() {
        let changes = |other: &[(&str, &str)]| {
            let steps = window().changes(&sent(other)).unwrap();
            serde_json::to_string(&steps[1..]).unwrap()
        };
        assert_eq!(changes(&[]), "[]");
        // The same amount written in another way, too.
        assert_eq!(changes(&[("amount", "119")]), "[]");
        assert_eq!(changes(&[("amount", "11,5")]), r#"[[["amount",11.5]]]"#);
        let both = [("communication", ""), ("journal_id", "8")];
        let expected = r#"[[["journal_id",8]],[["communication",false]]]"#;
        assert_eq!(changes(&both), expected);
        // What is pressed is another amount.
        let pressed = [("installments_switch_html", "")];
        assert_eq!(changes(&pressed), r#"[[["amount",50.5]]]"#);
        let mut unticked = sent(&[]);
        unticked.remove("group_payment");
        let steps = window().changes(&unticked).unwrap();
        assert_eq!(steps[1], [("group_payment".to_owned(), Json::Bool(false))]);
    }

    /// What the page did not offer is refused, and says of which field.
    #[test]
    fn nothing_else_can_be_sent() {
        for (name, value) in [
            ("journal_id", "9"),
            ("journal_id", ""),
            ("amount", "a lot"),
            ("amount", "inf"),
            ("payment_date", "30.12.2026"),
        ] {
            let refused = window().changes(&sent(&[(name, value)])).unwrap_err();
            assert_eq!(refused, format!("{}: {value}", name.to_uppercase()));
        }
        // A field that it has not is no field.
        let steps = window().changes(&sent(&[("company_id", "2")])).unwrap();
        assert!(window().has_steps(&steps));
    }

    /// The changes come back from the browser, so they are held to the same.
    #[test]
    fn a_change_that_comes_back_is_what_was_offered() {
        let window = window();
        for (name, value, offered) in [
            ("journal_id", json!(8), true),
            ("journal_id", json!(9), false),
            ("journal_id", json!(false), false),
            ("journal_id", json!([8]), false),
            ("group_payment", json!(false), true),
            ("group_payment", json!(1), false),
            ("amount", json!(12), true),
            ("amount", json!("12"), false),
            ("payment_date", json!("2026-01-31"), true),
            ("payment_date", json!("today"), false),
            ("communication", json!(false), true),
            ("communication", json!(["x"]), false),
            ("company_id", json!(2), false),
            ("installments_switch_html", json!(50.5), false),
        ] {
            assert_eq!(window.offers(name, &value), offered, "{name} {value}");
        }
        assert!(window.can("pay") && !window.can("unlink"));
        for (name, value, is) in [
            ("journal_id", json!(7), true),
            ("journal_id", json!(8), false),
            ("group_payment", json!(true), true),
            ("amount", json!(119), true),
            ("amount", json!(50.5), false),
            ("communication", json!("INV/1"), true),
            ("company_id", json!(2), false),
        ] {
            assert_eq!(window.has(name, &value), is, "{name} {value}");
        }
    }

    /// Of several boxes a page sends those that are ticked, each by its own name.
    #[test]
    fn several_boxes_are_one_change() {
        let one = |key: &str, now| (key.to_owned(), key.to_owned(), now);
        let ways = Input::Some(vec![one("manual", true), one("peppol", false)]);
        let whom = Input::Some(vec![one("7", true), one("8", true)]);
        let window = Window {
            entries: vec![field("ways", ways), field("mail_partner_ids", whom)],
            steps: "[]".to_owned(),
            ..window()
        };
        let changes = |boxes: &[&str]| {
            let sent = boxes.iter().map(|name| ((*name).to_owned(), String::new()));
            serde_json::to_string(&window.changes(&sent.collect()).unwrap()).unwrap()
        };
        let whom = ["mail_partner_ids.7", "mail_partner_ids.8"];
        assert_eq!(changes(&["ways.manual", whom[0], whom[1]]), "[]");
        let other = changes(&["ways.peppol", whom[1]]);
        let expected = r#"[[["ways",["peppol"]]],[["mail_partner_ids",[8]]]]"#;
        assert_eq!(other, expected);
        // A box that it does not have is none.
        let none = changes(&["ways.email", whom[0], whom[1]]);
        assert_eq!(none, r#"[[["ways",[]]]]"#);
        for (value, offered, is) in [
            (json!(["manual"]), true, true),
            (json!([]), true, false),
            (json!(["peppol", "manual"]), true, false),
            (json!(["email"]), false, false),
            (json!("manual"), false, false),
        ] {
            assert_eq!(window.offers("ways", &value), offered, "{value}");
            assert_eq!(window.has("ways", &value), is, "{value}");
        }
    }

    #[test]
    fn every_language_has_the_same_entries() {
        let entries = |window: &Json| {
            let all = list(&window[0]).unwrap().iter();
            let kept = all.map(|entry| (entry[1].clone(), entry[2].clone(), entry[4].clone()));
            kept.map(|(hidden, what, fixed)| match what.is_string() {
                true => (hidden, what, fixed),
                false => (hidden, Json::Null, fixed),
            })
            .collect::<Vec<_>>()
        };
        let does = |window: &Json| {
            let all = list(&window[1]).unwrap().iter();
            all.map(|of| (of[0].clone(), of[1].clone()))
                .collect::<Vec<_>>()
        };
        for (of, said) in [
            (PAYMENT, "Zahlungen erstellen"),
            (CREDIT, "Stornieren"),
            (SEND, "Senden"),
        ] {
            let (english, german) = (row(of, "en_US").unwrap(), row(of, "de_DE").unwrap());
            assert_eq!(entries(&german), entries(&english));
            assert_eq!(does(&german), does(&english));
            assert_eq!(german[1][0][2], said);
            // One method can have two buttons, by what they say.
            let methods = list(&english[1]).unwrap().iter();
            let methods: Vec<&str> = methods.map(|of| of[1].as_str().unwrap()).collect();
            assert!(methods.iter().all(|method| of.does.contains(method)));
            assert!(of.does.iter().all(|method| methods.contains(method)));
            assert!(row(of, "xx_XX").is_err());
            let fields = row(of, "*").unwrap();
            let known = names(&fields[0]).unwrap();
            for (_, name, _) in entries(&english) {
                assert!(name.is_null() || known.contains(&name.as_str().unwrap()));
            }
        }
    }

    #[test]
    fn a_warning_says_its_message() {
        assert_eq!(messages(&Value::Bool(false)).unwrap(), [""; 0]);
        let said = json!({ "paid": { "message": "Do not pay twice.", "level": "danger" } });
        let warnings = |of: &Json| {
            let Json::Object(of) = of else { unreachable!() };
            let dict = |of: &serde_json::Map<String, Json>| {
                let mut all = Dict::default();
                for (name, value) in of {
                    all.insert(Value::str(name.as_str()), decode_json(value))
                        .unwrap();
                }
                Value::dict(all)
            };
            let mut all = Dict::default();
            for (name, value) in of {
                let warning = dict(value.as_object().unwrap());
                all.insert(Value::str(name.as_str()), warning).unwrap();
            }
            messages(&Value::dict(all))
        };
        assert_eq!(warnings(&said).unwrap(), ["Do not pay twice."]);
        assert!(warnings(&json!({ "paid": { "level": "danger" } })).is_err());
    }

    #[test]
    fn a_hint_is_read_as_a_text() {
        let html = "<p>This is all.<br>Pay <span class=\"x\">a &amp; b</span>.</p>";
        assert_eq!(plain(html), "This is all. Pay a & b.");
    }
}
