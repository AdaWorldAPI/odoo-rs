//! The lists of moves that Odoo's menu has for a user.
//!
//! `scripts/oracle/export_menus.py` takes them from there, in every language: what a list
//! is called and stands under, the groups that see it, which moves it finds when it is
//! opened, and its columns. What is not in Odoo's menu for somebody is no list here.

use ruff_python_polyfill::{ops, Args, Exc, Value, R};
use serde_json::{json, Value as Json};

use crate::Session;

const SAID: &str = include_str!("../../../harvest/views/account_move_menus.tsv");

/// A list, in the language of the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    /// The name that Odoo's source has for it.
    pub name: String,
    pub caption: String,
    /// What it stands under.
    pub section: String,
    /// Of each of these the user is in one.
    groups: Vec<String>,
    /// Which moves it finds, as a domain of Odoo.
    pub(crate) domain: Json,
    pub(crate) columns: Vec<Column>,
}

/// A field that a list shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Column {
    pub field: String,
    pub caption: String,
    /// The groups that see it, if not everybody does.
    groups: Option<String>,
}

fn wrong(what: &str) -> Exc {
    Exc::type_error(format!("the lists of the menu: {what}"))
}

/// The lists in a language, or else in English.
fn said(language: &str) -> R<Vec<Menu>> {
    let rows = || {
        let rows = SAID.lines().filter(|line| !line.starts_with('#')).skip(1);
        rows.filter_map(|line| line.split_once('\t'))
    };
    let of = |language: &str| rows().find(|(all, _)| all.split(',').any(|known| known == language));
    let (_, menus) = of(language)
        .or_else(|| of("en_US"))
        .ok_or_else(|| wrong("no language"))?;
    let menus: Json = serde_json::from_str(menus).map_err(|e| wrong(&e.to_string()))?;
    let list = |of: &Json| of.as_array().cloned().ok_or_else(|| wrong("a list"));
    let text = |of: &Json| {
        let of = of.as_str().map(str::to_owned);
        of.ok_or_else(|| wrong("a text"))
    };
    // JSON has no word for a tuple, and a condition is one.
    let term = |term: Json| match term {
        Json::Array(_) => json!({ "tuple": term }),
        operator => operator,
    };
    let menu = |of: &Json| {
        let groups = list(&of[3])?.into_iter().map(|any| {
            let any = list(&any)?.iter().map(text).collect::<R<Vec<_>>>()?;
            Ok(any.join(","))
        });
        let column = |of: &Json| {
            Ok(Column {
                field: text(&of[0])?,
                caption: text(&of[1])?,
                groups: of[2].as_str().map(str::to_owned),
            })
        };
        Ok(Menu {
            name: text(&of[0])?,
            caption: text(&of[1])?,
            section: text(&of[2])?,
            groups: groups.collect::<R<_>>()?,
            domain: list(&of[4])?.into_iter().map(term).collect(),
            columns: list(&of[5])?.iter().map(column).collect::<R<_>>()?,
        })
    };
    list(&menus)?.iter().map(menu).collect()
}

/// Every field that is a column of one of the lists.
///
/// # Errors
///
/// When the table is not one of lists.
pub fn columns() -> Result<Vec<String>, String> {
    let menus = said("en_US").map_err(|e| e.to_string())?;
    let mut all: Vec<String> = Vec::new();
    for Column { field, .. } in menus.into_iter().flat_map(|menu| menu.columns) {
        if !all.contains(&field) {
            all.push(field);
        }
    }
    Ok(all)
}

/// The lists that find moves of a type, the ones first that are for some types only.
///
/// # Errors
///
/// When the table is not one of lists.
pub fn of_type(kind: &str) -> Result<Vec<String>, String> {
    let menus = said("en_US").map_err(|e| e.to_string())?;
    let is_of = |term: &Json| {
        let [field, operator, value] = &term["tuple"].as_array()?[..] else {
            return None;
        };
        match (field.as_str()?, operator.as_str()?) {
            ("move_type", "=") => Some(value == kind),
            ("move_type", "in") => Some(value.as_array()?.iter().any(|one| one == kind)),
            _ => None,
        }
    };
    // Each condition with whether it is of a type at all, `|` standing before its two.
    let found = |menu: &Menu| -> Option<bool> {
        let mut open: Vec<(bool, bool)> = Vec::new();
        for term in menu.domain.as_array()?.iter().rev() {
            let one = match term.as_str() {
                None => is_of(term).map_or((true, false), |holds| (holds, true)),
                Some("|") => {
                    let (a, b) = (open.pop()?, open.pop()?);
                    (a.0 || b.0, a.1 || b.1)
                }
                Some(_) => return None,
            };
            open.push(one);
        }
        let all = open.iter().all(|(holds, _)| *holds);
        all.then(|| open.iter().any(|(_, of_type)| *of_type))
    };
    let mut all: Vec<(bool, String)> = Vec::new();
    for menu in menus {
        if let Some(of_type) = found(&menu) {
            all.push((!of_type, menu.name));
        }
    }
    all.sort_by_key(|(any_type, _)| *any_type);
    Ok(all.into_iter().map(|(_, name)| name).collect())
}

/// Those that the user has, in the order of the menu.
pub(crate) fn of_session(session: &Session) -> R<Vec<Menu>> {
    let user = ops::attr(&session.ctx, &Value::Env(session.store.env()), "user")?;
    let sees = |groups: &String| {
        let any = Args::new().pos(Value::str(&**groups));
        ops::truth(&session.call(&user, "has_groups", any)?)
    };
    let mut all = Vec::new();
    for mut menu in said(&session.language())? {
        let mut here = true;
        for groups in &menu.groups {
            here = here && sees(groups)?;
        }
        if !here {
            continue;
        }
        let mut columns = Vec::new();
        for column in menu.columns {
            if column.groups.as_ref().map_or(Ok(true), sees)? {
                columns.push(column);
            }
        }
        menu.columns = columns;
        all.push(menu);
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every language has the same lists, with captions of its own.
    #[test]
    fn a_list_is_the_same_in_every_language() {
        let english = said("en_US").unwrap();
        assert_eq!(english.len(), 5);
        let german = said("de_DE").unwrap();
        for (one, other) in english.iter().zip(&german) {
            assert_eq!((&one.name, &one.domain), (&other.name, &other.domain));
            let fields = |menu: &Menu| -> Vec<String> {
                menu.columns.iter().map(|of| of.field.clone()).collect()
            };
            assert_eq!(fields(one), fields(other));
            assert_ne!(one.caption, other.caption);
        }
        assert_eq!(german[0].caption, "Ausgangsrechnungen");
        // One that Odoo has no texts in is in English.
        assert_eq!(said("xx_XX").unwrap(), english);
    }

    #[test]
    fn a_move_has_a_list() {
        let first = |kind: &str| of_type(kind).unwrap().remove(0);
        for (kind, list) in [
            ("out_invoice", "account.menu_action_move_out_invoice_type"),
            ("out_receipt", "account.menu_action_move_out_invoice_type"),
            ("out_refund", "account.menu_action_move_out_refund_type"),
            ("in_invoice", "account.menu_action_move_in_invoice_type"),
            ("in_refund", "account.menu_action_move_in_refund_type"),
            ("entry", "account.menu_action_move_journal_line_form"),
        ] {
            assert_eq!(first(kind), list, "{kind}");
        }
    }
}
