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

use crate::{behaviour, i18n, perform_and, within, Action, Context, Done, Session, MOVE};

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

/// Press a button of a move. The answer is the name of what Odoo's client opens
/// then, as the question whether an unusual amount is right. The transaction is the
/// caller's, as with [`perform`](crate::perform).
pub fn press_on(
    tx: &mut Transaction<'_>,
    context: Context,
    id: i32,
    name: &str,
) -> Done<Option<String>> {
    let name = name.to_owned();
    perform_and(tx, context, &Action::Button { id, name })
}

/// The buttons, each with its context.
fn offered(session: &Session, record: &Value) -> R<Vec<(Button, Value)>> {
    let views = session.records("ir.ui.view", &[]);
    let all = session.call(&views, "_move_buttons", Args::new().pos(record.clone()))?;
    let env = session.store.env();
    let language = env.context.get(&Value::str("lang")).map(told);
    let language = language.unwrap_or_default();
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

pub(crate) fn press(session: &Session, record: &Value, name: &str) -> R<Option<String>> {
    let mut all = offered(session, record)?.into_iter();
    let found = all.find(|(button, _)| button.name == name);
    let (button, context) =
        found.ok_or_else(|| Exc::not_lowered(format!("no button {name} on this move now")))?;
    let address = button.address;
    let address = address.ok_or_else(|| Exc::not_lowered(format!("the button {name}")))?;
    let Value::Dict(context) = &context else {
        return Err(Exc::type_error("a context"));
    };
    let context = context.borrow();
    let context = context.map.iter().fold(Args::new(), |args, (key, value)| {
        args.kw(&told(&key.0), value.clone())
    });
    let record = session.call(record, "with_context", context)?;
    let opens = session.act_at(&record, address, Args::new())?;
    // The client opens an action, and shows the move anew after anything else.
    let Value::Dict(opens) = &opens else {
        return Ok(None);
    };
    let title = opens.borrow().get(&Value::str("name")).map(told);
    Ok(Some(title.unwrap_or_default()))
}

/// A text, and nothing of what is none.
fn told(value: &Value) -> String {
    match value {
        Value::Str(text) => text.to_string(),
        _ => String::new(),
    }
}
