//! The window in which Odoo asks before it posts a move, as when the amount of a
//! bill is not what the vendor's others are.
//!
//! `scripts/oracle/export_question.py` takes it from Odoo's view: what it says in
//! every language is a table, and when it shows what is compiled. The record behind
//! it is Odoo's too, with what it asks and what it does when somebody confirms.

use ruff_python_polyfill::{iter, ops, Args, Exc, Value, R};
use serde_json::Value as Json;

use crate::{Given, Session};

/// The model of the window.
pub(crate) const MODEL: &str = "validate.account.move";
/// What confirms it, as the view has it.
const CONFIRM: &str = "validate_move";
const SAID: &str = include_str!("../../../harvest/views/validate_account_move.tsv");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub title: String,
    pub paragraphs: Vec<Vec<Part>>,
    /// The captions of its two buttons.
    pub confirm: String,
    pub cancel: String,
}

/// What stands in a paragraph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    Text(String),
    /// Records, by their names.
    Names(Vec<String>),
    /// A box to tick: the field that it sets, and its caption.
    Box {
        name: String,
        caption: String,
    },
}

impl Question {
    /// The boxes that it has.
    pub fn boxes(&self) -> impl Iterator<Item = &str> {
        self.paragraphs
            .iter()
            .flatten()
            .filter_map(|part| match part {
                Part::Box { name, .. } => Some(&**name),
                _ => None,
            })
    }
}

fn wrong(what: &str) -> Exc {
    Exc::type_error(format!("the window of {MODEL}: {what}"))
}

/// The window in a language, or else in English.
fn said(language: &str) -> R<Json> {
    let rows = || {
        let rows = SAID.lines().filter(|line| !line.starts_with('#')).skip(1);
        rows.filter_map(|line| line.split_once('\t'))
    };
    let of = |language: &str| rows().find(|(all, _)| all.split(',').any(|known| known == language));
    let (_, window) = of(language)
        .or_else(|| of("en_US"))
        .ok_or_else(|| wrong("no language"))?;
    serde_json::from_str(window).map_err(|e| wrong(&e.to_string()))
}

/// What the window of a record says to the user, and the context that its button has.
fn shown(session: &Session, wizard: &Value) -> R<(Question, Value)> {
    let views = session.records("ir.ui.view", &[]);
    let given = session.call(&views, "_question", Args::new().pos(wizard.clone()))?;
    let Value::Tuple(given) = &given else {
        return Err(wrong("no conditions"));
    };
    let [conditions, Value::Tuple(does)] = &given[..] else {
        return Err(wrong("no conditions"));
    };
    let [Value::Str(method), context] = &does[..] else {
        return Err(wrong("no button"));
    };
    if &**method != CONFIRM {
        return Err(wrong("another button"));
    }
    let conditions = iter(conditions)?.collect()?;
    // A part or a paragraph without a number is always there.
    let shows = |number: &Json| match number.as_u64() {
        None => Ok(true),
        Some(at) => usize::try_from(at)
            .ok()
            .and_then(|at| conditions.get(at))
            .map(Value::truthy)
            .ok_or_else(|| wrong("no such condition")),
    };
    let text = |of: &Json| {
        of.as_str()
            .map(str::to_owned)
            .ok_or_else(|| wrong("a text"))
    };
    let list = |of: &Json| of.as_array().cloned().ok_or_else(|| wrong("a list"));

    let window = said(&session.language())?;
    let mut paragraphs = Vec::new();
    for paragraph in list(&window[1])? {
        if !shows(&paragraph[0])? {
            continue;
        }
        let mut parts = Vec::new();
        for part in list(&paragraph[1])? {
            if !shows(&part[1])? {
                continue;
            }
            parts.push(match part[0].as_str() {
                Some("text") => Part::Text(text(&part[2])?),
                Some("names") => {
                    let field = Value::str(text(&part[2])?);
                    let records = ops::getitem(&session.ctx, wizard, &field)?;
                    let name = |one: Value| match ops::attr(&session.ctx, &one, "display_name")? {
                        Value::Str(name) => Ok(name.to_string()),
                        _ => Ok(String::new()),
                    };
                    let all = iter(&records)?.collect()?;
                    Part::Names(all.into_iter().map(name).collect::<R<_>>()?)
                }
                Some("box") => Part::Box {
                    name: text(&part[2])?,
                    caption: text(&part[3])?,
                },
                _ => return Err(wrong("a part of another kind")),
            });
        }
        paragraphs.push(parts);
    }
    let question = Question {
        title: text(&window[0])?,
        paragraphs,
        confirm: text(&window[2])?,
        cancel: text(&window[3])?,
    };
    Ok((question, context.clone()))
}

/// What the window of a record asks.
pub(crate) fn of(session: &Session, wizard: &Value) -> R<Question> {
    Ok(shown(session, wizard)?.0)
}

/// Confirm the window of a record with these boxes ticked or not, as its client
/// does: it writes them and presses the button. The answer is what that opens.
pub(crate) fn confirm(session: &Session, wizard: &Value, boxes: &Given) -> R {
    let (question, context) = shown(session, wizard)?;
    if let Some((name, _)) = boxes
        .iter()
        .find(|(name, _)| !question.boxes().any(|known| known == name))
    {
        return Err(wrong(&format!("it does not ask for {name}")));
    }
    if !boxes.is_empty() {
        let values = Args::new().pos(Value::dict(session.dict(boxes)?));
        session.call(wizard, "write", values)?;
    }
    let wizard = session.with_context(wizard, &context)?;
    session.call(&wizard, CONFIRM, Args::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A language that Odoo does not translate it to reads English.
    #[test]
    fn the_window_is_in_a_language() {
        let title = |language| said(language).unwrap()[0].as_str().unwrap().to_owned();
        assert_eq!(title("de_DE"), "Buchungen bestätigen");
        assert_eq!(title("en_US"), "Confirm Entries");
        assert_eq!(title("xx_XX"), title(""));
    }
}
