//! The lists of moves, payments and contacts that Odoo's menu has for a user.
//!
//! `scripts/oracle/export_menus.py` takes them from there, in every language: what a list
//! is called and stands under, the groups that see it, which moves it finds, its columns,
//! what it is searched by, and its filters. What is not in Odoo's menu for somebody is no list here.

use ruff_python_polyfill::{ops, Args, Dict, Exc, Host as _, Value, R};
use serde_json::{json, Value as Json};

use crate::periods::Period;
use crate::{form, Session, MOVE, PARTNER, PAYMENT, PRODUCT};

const SAID: &str = include_str!("../../../harvest/views/menus.tsv");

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
    /// Of which model.
    pub model: String,
    /// The context in which the client asks for it.
    pub(crate) context: Json,
    /// What it finds, as a domain of Odoo.
    pub(crate) domain: Json,
    pub(crate) columns: Vec<Column>,
    /// What it is searched by: a caption, and what a text finds.
    pub search: String,
    searched: Json,
    pub filters: Vec<Filter>,
    /// The type of a new move, where somebody makes one from the list.
    pub makes: Option<String>,
}

/// What a list can be narrowed by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filter {
    pub name: String,
    pub caption: String,
    /// The number of its group: of these one holds, and of every group.
    pub group: u64,
    /// Whether it is set when somebody opens the list.
    pub is_set: bool,
    domain: Json,
    groups: Option<String>,
    /// The fields in it that another addon adds.
    needs: Vec<String>,
    /// The field of a date, where it is one by a period.
    date: Option<String>,
    /// The periods that the user can take, of such a one.
    pub period: Option<Period>,
}

/// A field that a list shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Column {
    pub field: String,
    pub caption: String,
    /// The groups that see it, if not everybody does.
    groups: Option<String>,
    /// For a number that is shown as an amount the field of its currency, and whether it
    /// keeps its own digits.
    pub money: Option<(String, bool)>,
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
    let domain = |of: &Json| -> R<Json> { Ok(list(of)?.into_iter().map(term).collect()) };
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
                money: match &of[3] {
                    Json::Null => None,
                    money => Some((text(&money[0])?, money[1] == true)),
                },
            })
        };
        let filter = |of: &Json| {
            Ok(Filter {
                name: text(&of[0])?,
                caption: text(&of[1])?,
                domain: domain(&of[2])?,
                group: of[3].as_u64().ok_or_else(|| wrong("a number"))?,
                is_set: of[4].as_bool().ok_or_else(|| wrong("whether it is set"))?,
                groups: of[5].as_str().map(str::to_owned),
                needs: list(&of[6])?.iter().map(text).collect::<R<_>>()?,
                date: of[7].as_str().map(str::to_owned),
                period: None,
            })
        };
        Ok(Menu {
            name: text(&of[0])?,
            caption: text(&of[1])?,
            section: text(&of[2])?,
            groups: groups.collect::<R<_>>()?,
            domain: domain(&of[4])?,
            columns: list(&of[5])?.iter().map(column).collect::<R<_>>()?,
            search: text(&of[6][0])?,
            searched: domain(&of[6][1])?,
            filters: list(&of[7])?.iter().map(filter).collect::<R<_>>()?,
            makes: of[8].as_str().map(str::to_owned),
            model: text(&of[9])?,
            context: of[10].clone(),
        })
    };
    list(&menus)?.iter().map(menu).collect()
}

/// One domain that holds where all of these do, or any of them.
fn joined(operator: &str, domains: impl IntoIterator<Item = Json>) -> Json {
    let mut all: Vec<Json> = Vec::new();
    let mut ends = 0;
    for domain in domains {
        let Json::Array(terms) = domain else { continue };
        if terms.is_empty() {
            continue;
        }
        // What stands beside each other in it holds together.
        let mut open = 0;
        for term in terms.iter().rev() {
            match term.as_str() {
                Some("|" | "&") => open -= 1,
                Some(_) => {}
                None => open += 1,
            }
        }
        all.extend((1..open).map(|_| json!("&")));
        all.extend(terms);
        ends += 1;
    }
    let operators = (1..ends).map(|_| json!(operator));
    operators.chain(all).collect()
}

/// A domain with what stands in it for the text that somebody looks for, and for the user.
fn filled(domain: &Json, text: &str, user: i32) -> Json {
    match domain {
        Json::Object(of) if of.contains_key("self") => json!(text),
        Json::Object(of) if of.contains_key("uid") => json!(user),
        Json::Object(of) => {
            let of = of.iter();
            of.map(|(key, value)| (key.clone(), filled(value, text, user)))
                .collect()
        }
        Json::Array(all) => all.iter().map(|one| filled(one, text, user)).collect(),
        other => other.clone(),
    }
}

impl Menu {
    /// Whether the form of its records is filled in here.
    #[must_use]
    pub fn fills(&self) -> bool {
        self.makes.is_some() || [PAYMENT, PARTNER, PRODUCT].contains(&&*self.model)
    }

    /// The context in which the client asks for the list.
    pub(crate) fn context(&self, session: &Session) -> R {
        let mut all = Dict::default();
        for (name, value) in self.context.as_object().into_iter().flatten() {
            all.insert(Value::str(&**name), session.argument(value)?)?;
        }
        Ok(Value::dict(all))
    }

    /// Whether a filter is set where somebody chose these, or else as the list begins.
    #[must_use]
    pub fn is_set(filter: &Filter, chosen: Option<&[String]>) -> bool {
        match &filter.period {
            Some(period) => !period.called(&Self::chosen(filter, chosen)).is_empty(),
            None => chosen.map_or(filter.is_set, |chosen| chosen.contains(&filter.name)),
        }
    }

    /// The periods that somebody chose of a filter. Each stands behind its name.
    #[must_use]
    pub fn chosen<'a>(filter: &Filter, chosen: Option<&'a [String]>) -> Vec<&'a str> {
        let all = chosen.unwrap_or_default().iter();
        let of = all.filter_map(|one| one.split_once(':'));
        of.filter(|(name, _)| *name == filter.name)
            .map(|(_, period)| period)
            .collect()
    }

    /// What is chosen after a click on a filter, or on one of its periods.
    #[must_use]
    pub fn toggled(&self, chosen: Option<&[String]>, name: &str, period: &str) -> Vec<String> {
        let mut all = Vec::new();
        for filter in &self.filters {
            let clicked = filter.name == name;
            if let Some(of) = &filter.period {
                let mut periods = Self::chosen(filter, chosen);
                if clicked {
                    periods = of.toggled(&periods, period);
                }
                all.extend(periods.iter().map(|one| format!("{}:{one}", filter.name)));
            } else if Self::is_set(filter, chosen) != clicked {
                all.push(filter.name.clone());
            }
        }
        all
    }

    /// Which moves it finds with these filters and this text, as Odoo's client asks.
    pub(crate) fn finds(&self, chosen: Option<&[String]>, text: &str, user: i32) -> Json {
        let set: Vec<&Filter> = self
            .filters
            .iter()
            .filter(|filter| Self::is_set(filter, chosen))
            .collect();
        let mut all = vec![self.domain.clone()];
        for (at, filter) in set.iter().enumerate() {
            if set[..at].iter().all(|other| other.group != filter.group) {
                let group = set.iter().filter(|other| other.group == filter.group);
                all.push(joined(
                    "|",
                    group.map(|filter| match &filter.period {
                        Some(period) => period.domain(&Self::chosen(filter, chosen)),
                        None => filter.domain.clone(),
                    }),
                ));
            }
        }
        if !text.is_empty() {
            all.push(self.searched.clone());
        }
        filled(&joined("&", all), text, user)
    }
}

/// Every field that is a column of one of the lists of this model.
///
/// # Errors
///
/// When the table is not one of lists.
pub fn columns(model: &str) -> Result<Vec<String>, String> {
    let menus = said("en_US").map_err(|e| e.to_string())?;
    let menus = menus.into_iter().filter(|menu| menu.model == model);
    let mut all: Vec<String> = Vec::new();
    for Column { field, .. } in menus.flat_map(|menu| menu.columns) {
        if !all.contains(&field) {
            all.push(field);
        }
    }
    Ok(all)
}

/// The model of a list.
///
/// # Errors
///
/// When the table is not one of lists.
pub fn model(menu: &str) -> Result<Option<String>, String> {
    let menus = said("en_US").map_err(|e| e.to_string())?;
    let of = menus.into_iter().find(|known| known.name == menu);
    Ok(of.map(|menu| menu.model))
}

/// The context of the form of a new record that somebody makes from this list, and nothing
/// where there is no such form here.
///
/// # Errors
///
/// When the table is not one of lists.
pub fn makes(menu: &str) -> Result<Option<Json>, String> {
    let menus = said("en_US").map_err(|e| e.to_string())?;
    let of = menus.into_iter().find(|known| known.name == menu);
    Ok(of.and_then(|menu| match &*menu.model {
        MOVE => menu.makes.as_deref().map(form::of_type),
        PAYMENT | PARTNER | PRODUCT => Some(menu.context),
        _ => None,
    }))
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
    // Each condition with whether it is of a type at all. An operator stands before its two.
    let found = |menu: &Menu| -> Option<bool> {
        let mut open: Vec<(bool, bool)> = Vec::new();
        for term in menu.finds(None, "", 0).as_array()?.iter().rev() {
            let one = match term.as_str() {
                None => is_of(term).map_or((true, false), |holds| (holds, true)),
                Some(operator) => {
                    let (a, b) = (open.pop()?, open.pop()?);
                    let holds = match operator {
                        "|" => a.0 || b.0,
                        "&" => a.0 && b.0,
                        _ => return None,
                    };
                    (holds, a.1 || b.1)
                }
            };
            open.push(one);
        }
        let all = open.iter().all(|(holds, _)| *holds);
        all.then(|| open.iter().any(|(_, of_type)| *of_type))
    };
    let mut all: Vec<(bool, String)> = Vec::new();
    for menu in menus.into_iter().filter(|menu| menu.model == MOVE) {
        if let Some(of_type) = found(&menu) {
            all.push((!of_type, menu.name));
        }
    }
    all.sort_by_key(|(any_type, _)| *any_type);
    Ok(all.into_iter().map(|(_, name)| name).collect())
}

/// The lists of payments that begin with those of this type of partner.
///
/// # Errors
///
/// When the table is not one of lists.
pub fn of_partner_type(kind: &str) -> Result<Vec<String>, String> {
    let menus = said("en_US").map_err(|e| e.to_string())?;
    let of = serde_json::json!(["partner_type", "=", kind]);
    let begins = |menu: &Menu| {
        let mut set = menu.filters.iter().filter(|filter| filter.is_set);
        let is_of = |filter: &Filter| {
            let terms = filter.domain.as_array();
            terms.is_some_and(|all| all.iter().any(|term| *term == of || term["tuple"] == of))
        };
        menu.model == PAYMENT && set.any(is_of)
    };
    let menus = menus.into_iter().filter(begins);
    Ok(menus.map(|menu| menu.name).collect())
}

/// Those that the user has, in the order of the menu.
pub(crate) fn of_session(session: &Session) -> R<Vec<Menu>> {
    let user = ops::attr(&session.ctx, &Value::Env(session.store.env()), "user")?;
    let sees = |groups: &String| {
        let any = Args::new().pos(Value::str(&**groups));
        ops::truth(&session.call(&user, "has_groups", any)?)
    };
    let periods = Period::of_session(session)?;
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
        let mut filters = Vec::new();
        for mut filter in menu.filters {
            let known = |field: &String| session.store.field_type(&menu.model, field).is_some();
            if filter.needs.iter().all(known) && filter.groups.as_ref().map_or(Ok(true), sees)? {
                filter.period = filter.date.as_deref().map(|field| periods.of(field));
                filters.push(filter);
            }
        }
        menu.filters = filters;
        all.push(menu);
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use ruff_python_polyfill::Date;

    use super::*;

    /// Every language has the same lists, with captions of its own.
    #[test]
    fn a_list_is_the_same_in_every_language() {
        let english = said("en_US").unwrap();
        assert_eq!(english.len(), 11);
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

    /// A click on a period leaves the other filters as they are, and holds besides them.
    #[test]
    fn a_period_is_chosen_beside_the_filters() {
        let mut menu = said("en_US").unwrap().remove(0);
        let day = Date::parse("2027-01-01").unwrap();
        let periods = Period::on(day, "en_US").unwrap();
        for filter in &mut menu.filters {
            filter.period = filter.date.as_deref().map(|field| periods.of(field));
        }
        let begins = menu.finds(None, "", 7);
        let chosen = menu.toggled(None, "invoice_date", "month-1");
        assert_eq!(
            chosen[chosen.len() - 2..],
            ["invoice_date:month-1", "invoice_date:year-1"]
        );
        let of = |chosen: &[String]| {
            let all = menu.filters.iter();
            let all = all.filter(|filter| Menu::is_set(filter, Some(chosen)));
            all.map(|filter| filter.name.clone()).collect::<Vec<_>>()
        };
        let set = menu.filters.iter().filter(|filter| filter.is_set);
        let mut set: Vec<String> = set.map(|filter| filter.name.clone()).collect();
        set.push("invoice_date".to_owned());
        assert_eq!(of(&chosen), set);
        let found = menu.finds(Some(&chosen), "", 7);
        let last = json!({ "tuple": ["invoice_date", "<=", "2026-12-31"] });
        assert_eq!(found.as_array().unwrap().last(), Some(&last));
        // And without its year it is as it was.
        let back = menu.toggled(Some(&chosen), "invoice_date", "year-1");
        assert_eq!(menu.finds(Some(&back), "", 7), begins);
    }

    /// As Odoo's client joins them: one filter of each group, and the text besides.
    #[test]
    fn filters_and_a_text_are_joined() {
        let all = said("en_US").unwrap();
        let finds = |chosen: Option<&[&str]>, text: &str| {
            let chosen: Option<Vec<String>> =
                chosen.map(|all| all.iter().map(|name| (*name).to_owned()).collect());
            let domain = all[0].finds(chosen.as_deref(), text, 7);
            let domain = domain.as_array().unwrap().iter().map(|term| match term {
                Json::String(operator) => operator.clone(),
                term => format!(
                    "{} {}",
                    term["tuple"][0].as_str().unwrap(),
                    term["tuple"][2]
                ),
            });
            domain.collect::<Vec<_>>().join(" ")
        };
        let types = r#"move_type ["out_invoice","out_refund","out_receipt"]"#;
        let begins = r#"| move_type "out_invoice" move_type "out_receipt""#;
        assert_eq!(finds(None, ""), format!("& {types} {begins}"));
        assert_eq!(finds(Some(&[]), ""), types);
        assert_eq!(
            finds(Some(&["myinvoices", "draft", "none"]), ""),
            format!(r#"& & {types} invoice_user_id 7 state "draft""#)
        );
        // One that has more than one condition is still one.
        assert_eq!(
            finds(Some(&["open", "in_payment"]), ""),
            format!(
                r#"& {types} | & & state "cancel" payment_state ["not_paid","partial"] move_type "entry" & state "posted" payment_state "in_payment""#
            )
        );
        assert_eq!(
            finds(Some(&[]), "a\"b"),
            format!(
                r#"& {types} | | | | name "a\"b" invoice_origin "a\"b" ref "a\"b" payment_reference "a\"b" partner_id "a\"b""#
            )
        );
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
