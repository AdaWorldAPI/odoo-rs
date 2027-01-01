//! The buttons in the head of the form of a move or a payment: which there are for whom
//! and when, and what each does.
//!
//! Odoo's view has a condition for every button, the groups that see it and the
//! context that it calls its method with. `scripts/oracle/export_buttons.py` takes
//! them from there, and they are compiled as Odoo's methods are. The method stands
//! at an address ([`behaviour`](crate::behaviour)): ON is the class with the move,
//! WHEN is that somebody presses, DO the arm.

use postgres::Transaction;
use ruff_python_polyfill::{iter, ops, Args, Dict, Exc, Value, R};

use crate::question::{self, Question};
use crate::{
    behaviour, i18n, perform_and, within, wizard, Action, Context, Done, Given, Session, MOVE,
    PAYMENT,
};

/// The forms that have some: the model, the method that says which, and the view.
const HEADS: [(&str, &str, &str); 2] = [
    (MOVE, "_move_buttons", "account.view_move_form"),
    (
        PAYMENT,
        "_payment_buttons",
        "account.view_account_payment_form",
    ),
];

/// The method of the buttons that open the window in which an invoice is sent.
pub(crate) const SEND: &str = "action_invoice_sent";

/// A button that a user has now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button {
    /// The method that it calls.
    pub name: String,
    /// In the language of the user.
    pub caption: String,
    /// What the user is asked before.
    pub confirm: String,
    /// `ON :: DO`, or none where the method is not compiled.
    pub address: Option<u32>,
}

/// What Odoo's client opens after a button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub title: String,
    /// What it asks, where that is known here. Then nothing else was done yet.
    pub asks: Option<Asks>,
    /// The move that it shows, by its id and type, if it is the form of one.
    pub shows: Option<(i32, String)>,
}

/// A window that is known here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asks {
    Question(Question),
    /// To be filled in, as that of a payment.
    Wizard(wizard::Window),
}

/// What somebody does in such a window.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// To confirm the question with these boxes.
    Boxes(Given),
    /// To make these changes in a window that is filled in, and to look at it.
    Change(wizard::Steps),
    /// To make them, and to press the button of this method there.
    Do(wizard::Steps, String),
}

/// The buttons that the form of a record of the company has for the user, in Odoo's
/// order, and none where the user may see no such record.
pub fn of(
    tx: &mut Transaction<'_>,
    context: Context,
    company: i32,
    on: &str,
    id: i32,
) -> Done<Vec<Button>> {
    within(tx, context, Some(company), &[], |session, _| {
        Ok(of_session(session, &session.found_of(on, company, id)?)?)
    })
}

pub(crate) fn of_session(session: &Session, found: &Value) -> R<Vec<Button>> {
    if session.ids(found)?.is_empty() {
        return Ok(Vec::new());
    }
    let all = offered(session, found)?;
    Ok(all.into_iter().map(|(button, _)| button).collect())
}

/// Press a button of a record of the model `on`. The answer is what Odoo's client opens then, as the
/// question whether an unusual amount is right. With `answer` something is done in
/// that window at once. The transaction is the caller's, as with
/// [`perform`](crate::perform).
pub fn press_on(
    tx: &mut Transaction<'_>,
    context: Context,
    on: &'static str,
    id: i32,
    name: &str,
    answer: Option<Answer>,
) -> Done<Option<Window>> {
    let name = name.to_owned();
    let action = Action::Button {
        on,
        id,
        name,
        answer,
    };
    perform_and(tx, context, &action)
}

fn model_of(records: &Value) -> &str {
    match records {
        Value::Records(records) => &records.model,
        _ => "",
    }
}

/// The buttons, each with its context.
fn offered(session: &Session, record: &Value) -> R<Vec<(Button, Value)>> {
    let on = model_of(record);
    let Some((_, which, view)) = HEADS.iter().find(|(model, ..)| *model == on) else {
        return Ok(Vec::new());
    };
    let views = session.records("ir.ui.view", &[]);
    let all = session.call(&views, which, Args::new().pos(record.clone()))?;
    let language = session.language();
    let one = |button: &Value| {
        let Value::Tuple(parts) = button else {
            return Err(Exc::type_error("a button"));
        };
        let [Value::Str(name), Value::Str(caption), context, Value::Str(confirm)] = &parts[..]
        else {
            return Err(Exc::type_error("a button"));
        };
        let said = |text: &str| i18n::text(view, &language, text).unwrap_or(text).to_owned();
        let button = Button {
            name: name.to_string(),
            caption: said(caption),
            confirm: said(confirm),
            address: behaviour::address(on, name),
        };
        Ok((button, context.clone()))
    };
    iter(&all)?.collect()?.iter().map(one).collect()
}

pub(crate) fn press(
    session: &Session,
    record: &Value,
    name: &str,
    answer: Option<&Answer>,
) -> R<Option<Window>> {
    let mut all = offered(session, record)?.into_iter();
    let found = all.find(|(button, _)| button.name == name);
    let (button, context) =
        found.ok_or_else(|| Exc::not_lowered(format!("no button {name} here now")))?;
    let address = button.address;
    let address = address.ok_or_else(|| Exc::not_lowered(format!("the button {name}")))?;
    let record = session.with_context(record, &context)?;
    let opens = after_layout(session.act_at(&record, address, Args::new())?);
    if let Some(known) = part(&opens, "res_model").and_then(|model| wizard::of(&told(&model))) {
        let (steps, does) = match answer {
            Some(Answer::Change(steps)) => (steps.clone(), None),
            Some(Answer::Do(steps, does)) => (steps.clone(), Some(&**does)),
            _ => (Vec::new(), None),
        };
        // The client keeps the context of the button, and says on what it was pressed.
        let contexts = [
            context,
            active(&record, &session.ids(&record)?)?,
            of_action(&opens)?,
        ];
        let (mut window, done) = wizard::fill(session, known, &contexts, &steps, does)?;
        window.title = title(&opens);
        return match done {
            Some(opens) => opened(session, &opens),
            None => Ok(Some(Window {
                title: window.title.clone(),
                asks: Some(Asks::Wizard(window)),
                shows: None,
            })),
        };
    }
    match (asks(session, &opens), answer) {
        (Some(wizard), Some(Answer::Boxes(boxes))) => {
            opened(session, &question::confirm(session, &wizard, boxes)?)
        }
        _ => opened(session, &opens),
    }
}

/// An administrator whose company has no layout for its documents is first asked by Odoo
/// for one, and goes on from there. That window is not here: this goes on at once, as it
/// does for everybody else.
fn after_layout(opens: Value) -> Value {
    let model = part(&opens, "res_model");
    let asks = model.is_some_and(|model| told(&model) == "base.document.layout");
    let next = part(&opens, "context").filter(|_| asks);
    next.and_then(|context| part(&context, "report_action"))
        .unwrap_or(opens)
}

/// What an action has by this name.
fn part(opens: &Value, name: &str) -> Option<Value> {
    let Value::Dict(opens) = opens else {
        return None;
    };
    let found = opens.borrow().get(&Value::str(name)).cloned();
    found
}

fn title(opens: &Value) -> String {
    part(opens, "name").as_ref().map(told).unwrap_or_default()
}

/// What the client adds to the context of an action: the record that it is from.
fn active(record: &Value, ids: &[i32]) -> R {
    let mut all = Dict::default();
    let ids: Vec<Value> = ids.iter().map(|id| Value::Int((*id).into())).collect();
    all.insert(Value::str("active_model"), Value::str(model_of(record)))?;
    if let [id] = &ids[..] {
        all.insert(Value::str("active_id"), id.clone())?;
    }
    all.insert(Value::str("active_ids"), Value::list(ids))?;
    Ok(Value::dict(all))
}

/// The context that an action has. One that is stored is a text, for the client to read.
fn of_action(opens: &Value) -> R {
    match part(opens, "context") {
        Some(context @ Value::Dict(_)) => Ok(context),
        None | Some(Value::None | Value::Bool(false)) => Ok(Value::dict(Dict::default())),
        Some(Value::Str(text)) if text.trim() == "{}" => Ok(Value::dict(Dict::default())),
        Some(_) => Err(Exc::not_lowered("the context of a stored action")),
    }
}

/// The record of the window that asks, if an action opens that one.
fn asks(session: &Session, opens: &Value) -> Option<Value> {
    match (part(opens, "res_model"), part(opens, "res_id")) {
        (Some(Value::Str(model)), Some(Value::Int(id))) if &*model == question::MODEL => {
            let env = session.store.env();
            Some(Value::records(question::MODEL, vec![id], env))
        }
        _ => None,
    }
}

/// The client opens an action, and shows the move anew after anything else.
fn opened(session: &Session, opens: &Value) -> R<Option<Window>> {
    if !matches!(opens, Value::Dict(_)) {
        return Ok(None);
    }
    let said = |name| part(opens, name).as_ref().map(told).unwrap_or_default();
    if said("type") == "ir.actions.act_window_close" {
        return Ok(None);
    }
    let shows = match (&*said("res_model"), part(opens, "res_id")) {
        (MOVE, Some(Value::Int(id))) => {
            let id = i32::try_from(id).map_err(|_| Exc::type_error("the id of a move"))?;
            let kind = ops::attr(&session.ctx, &session.records(MOVE, &[id]), "move_type")?;
            Some((id, told(&kind)))
        }
        _ => None,
    };
    let question = asks(session, opens).map(|wizard| question::of(session, &wizard));
    Ok(Some(Window {
        title: title(opens),
        asks: question.transpose()?.map(Asks::Question),
        shows,
    }))
}

/// A text, and nothing of what is none.
fn told(value: &Value) -> String {
    match value {
        Value::Str(text) => text.to_string(),
        _ => String::new(),
    }
}
