//! The lines of a move, in the tabs of Odoo's form.
//!
//! Which tabs and columns there are is what Odoo's view has for this move and this user,
//! taken from there by `scripts/oracle/export_buttons.py` and compiled. How a line that is
//! a section looks, and one with a product, is what Odoo's client makes of it:
//! `section_and_note_fields_backend.js` and `product_name_and_description.js`.

use ruff_python_polyfill::{iter, ops, Args, Exc, Value, R};

use crate::read::{labels, show, text, Label, Named};
use crate::{i18n, Session};

const LINE: &str = "account.move.line";
/// Where the captions are from, and those of Odoo's client.
const VIEW: &str = "account.view_move_form";
const CLIENT: &str = "web:account";

/// A tab with lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    pub caption: String,
    pub columns: Vec<Label>,
    pub lines: Vec<Line>,
    /// Below each column its sum, or nothing where the tab has none.
    pub sums: Vec<String>,
    /// What the lines come to, by their taxes, and what of that is paid.
    pub totals: Vec<Total>,
}

/// An amount below the lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Total {
    pub caption: String,
    pub amount: String,
    /// Whether it is one that the others lead to.
    pub is_sum: bool,
}

/// What a line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One with amounts.
    Amounts,
    Section,
    Subsection,
    Note,
}

/// A line: a cell for each column. That of a section has its name and what it adds up to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub kind: Kind,
    pub cells: Vec<String>,
}

/// A column as the view has it.
struct Column {
    of: Named,
    /// The kinds of a line that have nothing there.
    empty: Vec<String>,
    summed: bool,
    /// What a section adds up.
    added: bool,
}

fn wrong() -> Exc {
    Exc::type_error("the lines of a form")
}

fn parts(of: &Value) -> R<Vec<Value>> {
    iter(of)?.collect()
}

fn told(of: &Value) -> R<String> {
    match of {
        Value::Str(text) => Ok(text.to_string()),
        _ => Err(wrong()),
    }
}

/// The tabs of a move that the user sees.
pub(crate) fn of_session(session: &Session, record: &Value) -> R<Vec<Tab>> {
    let views = session.records("ir.ui.view", &[]);
    let all = session.call(&views, "_move_lines", Args::new().pos(record.clone()))?;
    let all = parts(&all)?;
    all.iter().map(|tab| one(session, record, tab)).collect()
}

fn one(session: &Session, of: &Value, tab: &Value) -> R<Tab> {
    let language = session.language();
    let said = |text: &str| i18n::text(VIEW, &language, text).unwrap_or(text).to_owned();
    let tab = parts(tab)?;
    let [caption, lines, columns, added, has_totals] = &tab[..] else {
        return Err(wrong());
    };
    let added: Vec<String> = parts(added)?.iter().map(told).collect::<R<_>>()?;
    let mut asked = Vec::new();
    for column in parts(columns)? {
        let column = parts(&column)?;
        let [name, caption, empty, summed] = &column[..] else {
            return Err(wrong());
        };
        let empty: Vec<String> = parts(empty)?.iter().map(told).collect::<R<_>>()?;
        asked.push((told(name)?, told(caption)?, empty, summed.truthy()));
    }
    let names: Vec<&str> = asked.iter().map(|(name, ..)| &**name).collect();
    let known = labels(session, LINE, &names)?;
    let columns = known.into_iter().zip(&asked);
    let mut columns: Vec<Column> = columns
        .map(|(mut of, (name, caption, empty, summed))| {
            if !caption.is_empty() {
                of.label.text = said(caption);
            }
            Column {
                of,
                empty: empty.clone(),
                summed: *summed,
                added: added.contains(name),
            }
        })
        .collect();
    // A product stands in one column with what is said of it.
    let has = |name| names.contains(&name);
    let title = match has("product_id") {
        true => "product_id",
        false => "name",
    };
    if has("product_id") {
        columns.retain(|column| column.of.label.name != "name");
    }
    let records = parts(lines)?;
    let kinds = records
        .iter()
        .map(|record| of_field(session, record, "display_type"));
    let kinds: Vec<String> = kinds.collect::<R<_>>()?;
    let sectioned = !added.is_empty();
    let mut all = Vec::new();
    for (at, (record, name)) in records.iter().zip(&kinds).enumerate() {
        let kind = match &**name {
            "line_section" if sectioned => Kind::Section,
            "line_subsection" if sectioned => Kind::Subsection,
            "line_note" if sectioned => Kind::Note,
            _ => Kind::Amounts,
        };
        let cell = |column: &Column| {
            let of = &column.of;
            if column.empty.contains(name) {
                return Ok(String::new());
            }
            let is_title = of.label.name == title;
            match kind {
                Kind::Amounts if is_title && title == "product_id" => product(session, record),
                Kind::Amounts => show(session, record, of),
                _ if is_title => of_field(session, record, "name"),
                Kind::Section | Kind::Subsection if column.added => {
                    let ends = |kind: &&String| {
                        **kind == "line_section"
                            || kind.as_str() == "line_subsection" && name == "line_subsection"
                    };
                    let next = kinds[at + 1..].iter().position(|kind| ends(&kind));
                    let end = next.map_or(records.len(), |next| at + 1 + next);
                    let within = records[at + 1..end].iter().zip(&kinds[at + 1..end]);
                    let within = within.filter(|(_, kind)| *kind != "line_subsection");
                    sum(session, record, of, within.map(|(record, _)| record))
                }
                _ => Ok(String::new()),
            }
        };
        let cells = columns.iter().map(cell).collect::<R<_>>()?;
        all.push(Line { kind, cells });
    }
    let mut sums = Vec::new();
    if let Some(first) = records
        .first()
        .filter(|_| columns.iter().any(|of| of.summed))
    {
        let below = columns.iter().map(|column| match column.summed {
            true => sum(session, first, &column.of, records.iter()),
            false => Ok(String::new()),
        });
        sums = below.collect::<R<_>>()?;
    }
    Ok(Tab {
        caption: said(&told(caption)?),
        columns: columns.into_iter().map(|column| column.of.label).collect(),
        lines: all,
        sums,
        totals: match has_totals.truthy() {
            true => totals(session, of)?,
            false => Vec::new(),
        },
    })
}

/// What stands below the lines of an invoice, as `tax_totals.xml` and `account_payment.xml`
/// of Odoo's client have it.
pub(crate) fn totals(session: &Session, of: &Value) -> R<Vec<Total>> {
    let language = session.language();
    let said = |text: &str| {
        let own = i18n::text(CLIENT, &language, text).unwrap_or(text);
        own.to_owned()
    };
    let part = |of: &Value, name: &str| ops::getitem(&session.ctx, of, &Value::str(name));
    let mut all = Vec::new();
    let mut add = |caption: String, currency: &Value, amount: Value, is_sum| -> R<()> {
        let amount = session.call(currency, "format", Args::new().pos(amount))?;
        all.push(Total {
            caption,
            amount: text(&amount)?,
            is_sum,
        });
        Ok(())
    };
    let own = part(of, "currency_id")?;
    let taxes = part(of, "tax_totals")?;
    if ops::truth(&taxes)? {
        for subtotal in parts(&part(&taxes, "subtotals")?)? {
            let base = part(&subtotal, "base_amount_currency")?;
            add(text(&part(&subtotal, "name")?)?, &own, base, true)?;
            for group in parts(&part(&subtotal, "tax_groups")?)? {
                let amount = part(&group, "tax_amount_currency")?;
                add(text(&part(&group, "group_name")?)?, &own, amount, false)?;
            }
        }
        let rounding = Value::str("cash_rounding_base_amount_currency");
        if ops::contains(&session.ctx, &taxes, &rounding)? {
            let amount = ops::getitem(&session.ctx, &taxes, &rounding)?;
            add(said("Rounding"), &own, amount, false)?;
        }
        let total = part(&taxes, "total_amount_currency")?;
        add(said("Total"), &own, total, true)?;
    }
    let paid = part(of, "invoice_payments_widget")?;
    if ops::truth(&paid)? {
        for payment in parts(&part(&paid, "content")?)? {
            let currency = i32::try_from(match part(&payment, "currency_id")? {
                Value::Int(id) => id,
                _ => return Err(wrong()),
            });
            let currency = currency.map_err(|_| wrong())?;
            let currency = session.records("res.currency", &[currency]);
            let caption = if ops::truth(&part(&payment, "is_exchange")?)? {
                said("Exchange Difference")
            } else {
                let on = match ops::truth(&part(&payment, "is_refund")?)? {
                    true => said("Reversed on"),
                    false => said("Paid on"),
                };
                let day = part(&payment, "date")?;
                let day = Args::new().pos(Value::Env(session.store.env())).pos(day);
                let day = od_generated::odoo_tools_misc__format_date(&session.ctx, day)?;
                format!("{on} {}", text(&day)?)
            };
            add(caption, &currency, part(&payment, "amount")?, false)?;
        }
    }
    let residual = labels(session, crate::MOVE, &["amount_residual"])?;
    let residual = residual.into_iter().next().ok_or_else(wrong)?;
    let open = part(of, "amount_residual")?;
    add(residual.label.text, &own, open, true)?;
    Ok(all)
}

/// The text of a field, which is empty where it has none.
fn of_field(session: &Session, record: &Value, name: &str) -> R<String> {
    match ops::getitem(&session.ctx, record, &Value::str(name))? {
        Value::None | Value::Bool(false) => Ok(String::new()),
        value => text(&value),
    }
}

/// The name of the product, and below it what else the line says.
fn product(session: &Session, record: &Value) -> R<String> {
    let product = ops::attr(&session.ctx, record, "product_id")?;
    let name = of_field(session, &product, "display_name")?;
    let label = of_field(session, record, "name")?;
    let label = label.replacen(&name, "", 1);
    let both = [name.trim(), label.trim()];
    let both: Vec<&str> = both.into_iter().filter(|part| !part.is_empty()).collect();
    Ok(both.join("\n"))
}

/// What a column of these records adds up to, in the currency that `like` has it in.
fn sum<'a>(
    session: &Session,
    like: &Value,
    of: &Named,
    records: impl Iterator<Item = &'a Value>,
) -> R<String> {
    let mut total = 0.0;
    for record in records {
        match ops::getitem(&session.ctx, record, &Value::str(&*of.label.name))? {
            Value::Float(amount) => total += amount,
            Value::Int(amount) => total += f64::from(i32::try_from(amount).map_err(|_| wrong())?),
            _ => {}
        }
    }
    let currency = ops::getitem(&session.ctx, like, &Value::str(&*of.currency))?;
    if !ops::truth(&currency)? {
        return Ok(ruff_python_polyfill::format::str(&Value::Float(total)));
    }
    let amount = Args::new().pos(Value::Float(total));
    text(&session.call(&currency, "format", amount)?)
}
