//! The buttons in the head of a move's form: which there are for whom and when,
//! and what each does.
//!
//! Odoo's view has a condition for every button, the groups that see it and the
//! context that it calls its method with. `scripts/oracle/export_buttons.py` takes
//! them from there, and they are compiled as Odoo's methods are. The method stands
//! at an address ([`behaviour`](crate::behaviour)): ON is the class with the move,
//! WHEN is that somebody presses, DO the arm.

use postgres::Transaction;
use ruff_python_polyfill::{iter, Args, Exc, Value, R};

use crate::question::{self, Question};
use crate::{
    behaviour, i18n, pay, perform_and, within, Action, Context, Done, Given, Session, MOVE,
    REGISTER,
};

/// Where the captions are from.
const VIEW: &str = "account.view_move_form";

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
}

/// A window that is known here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asks {
    Question(Question),
    Payment(pay::Window),
}

/// What somebody does in such a window.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// To confirm the question with these boxes.
    Boxes(Given),
    /// To make these changes in the window of a payment, and to look at it.
    Change(pay::Steps),
    /// To make them and to pay.
    Pay(pay::Steps),
}

/// The buttons that the form of a move of the company has for the user, in Odoo's
/// order, and none where the user may see no such move.
pub fn of(tx: &mut Transaction<'_>, context: Context, company: i32, id: i32) -> Done<Vec<Button>> {
    within(tx, context, Some(company), &[], |session, _| {
        let found = session.found(company, id)?;
        if session.ids(&found)?.is_empty() {
            return Ok(Vec::new());
        }
        let all = offered(session, &found)?;
        Ok(all.into_iter().map(|(button, _)| button).collect())
    })
}

/// Press a button of a move. The answer is what Odoo's client opens then, as the
/// question whether an unusual amount is right. With `answer` something is done in
/// that window at once. The transaction is the caller's, as with
/// [`perform`](crate::perform).
pub fn press_on(
    tx: &mut Transaction<'_>,
    context: Context,
    id: i32,
    name: &str,
    answer: Option<Answer>,
) -> Done<Option<Window>> {
    let name = name.to_owned();
    perform_and(tx, context, &Action::Button { id, name, answer })
}

/// The buttons, each with its context.
fn offered(session: &Session, record: &Value) -> R<Vec<(Button, Value)>> {
    let views = session.records("ir.ui.view", &[]);
    let all = session.call(&views, "_move_buttons", Args::new().pos(record.clone()))?;
    let language = session.language();
    let one = |button: &Value| {
        let Value::Tuple(parts) = button else {
            return Err(Exc::type_error("a button"));
        };
        let [Value::Str(name), Value::Str(caption), context, Value::Str(confirm)] = &parts[..]
        else {
            return Err(Exc::type_error("a button"));
        };
        let said = |text: &str| i18n::text(VIEW, &language, text).unwrap_or(text).to_owned();
        let button = Button {
            name: name.to_string(),
            caption: said(caption),
            confirm: said(confirm),
            address: behaviour::address(MOVE, name),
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
        found.ok_or_else(|| Exc::not_lowered(format!("no button {name} on this move now")))?;
    let address = button.address;
    let address = address.ok_or_else(|| Exc::not_lowered(format!("the button {name}")))?;
    let record = session.with_context(record, &context)?;
    let opens = session.act_at(&record, address, Args::new())?;
    if let Some(of_window) = pays(&opens) {
        // The client keeps the context of the button.
        let steps = match answer {
            Some(Answer::Change(steps) | Answer::Pay(steps)) => steps.clone(),
            _ => Vec::new(),
        };
        let contexts = [&context, &of_window];
        let pay = matches!(answer, Some(Answer::Pay(_)));
        let (window, done) = pay::fill(session, contexts, &steps, pay)?;
        return match done {
            Some(opens) => opened(session, &opens),
            None => Ok(Some(Window {
                title: window.title.clone(),
                asks: Some(Asks::Payment(window)),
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

/// The context of the window of a payment, if an action opens that one.
fn pays(opens: &Value) -> Option<Value> {
    let Value::Dict(opens) = opens else {
        return None;
    };
    let opens = opens.borrow();
    let of = |name| opens.get(&Value::str(name));
    match of("res_model") {
        Some(Value::Str(model)) if &**model == REGISTER => of("context").cloned(),
        _ => None,
    }
}

/// The record of the window that asks, if an action opens that one.
fn asks(session: &Session, opens: &Value) -> Option<Value> {
    let Value::Dict(opens) = opens else {
        return None;
    };
    let opens = opens.borrow();
    let of = |name| opens.get(&Value::str(name));
    match (of("res_model"), of("res_id")) {
        (Some(Value::Str(model)), Some(Value::Int(id))) if &**model == question::MODEL => {
            let env = session.store.env();
            Some(Value::records(question::MODEL, vec![*id], env))
        }
        _ => None,
    }
}

/// The client opens an action, and shows the move anew after anything else.
fn opened(session: &Session, opens: &Value) -> R<Option<Window>> {
    let Value::Dict(action) = opens else {
        return Ok(None);
    };
    let of = |name| action.borrow().get(&Value::str(name)).map(told);
    if of("type").as_deref() == Some("ir.actions.act_window_close") {
        return Ok(None);
    }
    let question = asks(session, opens).map(|wizard| question::of(session, &wizard));
    Ok(Some(Window {
        title: of("name").unwrap_or_default(),
        asks: question.transpose()?.map(Asks::Question),
    }))
}

/// A text, and nothing of what is none.
fn told(value: &Value) -> String {
    match value {
        Value::Str(text) => text.to_string(),
        _ => String::new(),
    }
}
