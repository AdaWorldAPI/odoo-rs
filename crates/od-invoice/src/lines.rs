//! The lines of a move, in the tabs of Odoo's form.
//!
//! Which tabs and columns there are is what Odoo's view has for this move and this user,
//! taken from there by `scripts/oracle/export_buttons.py` and compiled. How a line that is
//! a section looks, and one with a product, is what Odoo's client makes of it:
//! `section_and_note_fields_backend.js` and `product_name_and_description.js`.

use postgres::Transaction;
use ruff_python_polyfill::{iter, ops, Args, Exc, Value, R};

use crate::behaviour::at;
use crate::read::{labels, show, text, Label, Named};
use crate::{i18n, ActionError, Context, Session};

const LINE: &str = "account.move.line";
/// Where the captions are from, and those of Odoo's client.
const VIEW: &str = "account.view_move_form";
const CLIENT: &str = "web:account";
const OUTSTANDING: &str = "invoice_outstanding_credits_debits_widget";
/// What the client calls for a payment that is added, and for one that is undone.
pub const ASSIGN: &str = "js_assign_outstanding_line";
pub const REMOVE: &str = "js_remove_outstanding_partial";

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
    /// What else could pay them, which Odoo offers below.
    pub outstanding: Option<Outstanding>,
}

/// Payments and credit notes that are not used up, under their title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outstanding {
    pub caption: String,
    /// What the button of each is called.
    pub adds: String,
    pub lines: Vec<Credit>,
}

/// One of them, by its journal item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credit {
    pub item: i32,
    pub day: String,
    pub name: String,
    pub memo: String,
    pub amount: String,
    pub opens: Option<Opens>,
}

/// The record that a payment is shown by: a move with its type, or a payment with that of
/// its partner. One that a bank statement made has no list here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opens {
    pub model: &'static str,
    pub id: i32,
    pub kind: String,
}

/// How a part of an invoice was paid, by the partial reconciliation that says so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paid {
    pub partial: i32,
    /// What Odoo's window says of it, each with its caption.
    pub facts: Vec<(String, String)>,
    /// What the button is called that undoes it, which a difference of rates has not.
    pub undo: Option<String>,
    pub view: String,
    pub opens: Option<Opens>,
}

/// An amount below the lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Total {
    pub caption: String,
    pub amount: String,
    /// Whether it is one that the others lead to.
    pub is_sum: bool,
    /// Where it is a payment, on the page of a move.
    pub paid: Option<Paid>,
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
    let [caption, lines, columns, added, has_totals, has_outstanding] = &tab[..] else {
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
            true => totals(session, of, true)?,
            false => Vec::new(),
        },
        outstanding: match has_outstanding.truthy() {
            true => Some(outstanding(session, of)?),
            false => None,
        },
    })
}

fn part(session: &Session, of: &Value, name: &str) -> R {
    ops::getitem(&session.ctx, of, &Value::str(name))
}

fn number(of: &Value) -> R<i32> {
    match of {
        Value::Int(id) => i32::try_from(*id).map_err(|_| wrong()),
        _ => Err(wrong()),
    }
}

/// A day as the user's language has it.
fn day(session: &Session, day: Value) -> R<String> {
    let day = Args::new().pos(Value::Env(session.store.env())).pos(day);
    text(&od_generated::odoo_tools_misc__format_date(
        &session.ctx,
        day,
    )?)
}

/// What the client opens for a payment, as `action_open_business_doc` has it.
fn opens(session: &Session, payment: &Value) -> R<Option<Opens>> {
    let id = number(&part(session, payment, "move_id")?)?;
    let of = session.records(crate::MOVE, &[id]);
    let action = session.act_at(&of, at::MOVE_BUSINESS_DOC, Args::new())?;
    let id = number(&part(session, &action, "res_id")?)?;
    let model = told(&part(session, &action, "res_model")?)?;
    let (model, kind) = match &*model {
        crate::MOVE => (crate::MOVE, "move_type"),
        crate::PAYMENT => (crate::PAYMENT, "partner_type"),
        _ => return Ok(None),
    };
    let kind = of_field(session, &session.records(model, &[id]), kind)?;
    Ok(Some(Opens { model, id, kind }))
}

/// What the client's window says of a payment (`AccountPaymentPopOver`).
fn paid(session: &Session, payment: &Value) -> R<Paid> {
    let language = session.language();
    let said = |text: &str| {
        i18n::text(CLIENT, &language, text)
            .unwrap_or(text)
            .to_owned()
    };
    let of = |name: &str| of_field(session, payment, name);
    let beside = |text: String, more: String| match more.is_empty() {
        true => text,
        false => format!("{text} ({more})"),
    };
    let amount = beside(
        of("amount_company_currency")?,
        of("amount_foreign_currency")?,
    );
    let journal = beside(of("journal_name")?, of("payment_method_name")?);
    let mut facts = vec![
        (said("Amount:"), amount),
        (said("Memo:"), of("ref")?),
        (
            said("Date:"),
            day(session, part(session, payment, "date")?)?,
        ),
        (said("Journal:"), journal),
    ];
    let branch = of("company_name")?;
    if !branch.is_empty() {
        facts.push((said("Branch:"), branch));
    }
    let is_exchange = ops::truth(&part(session, payment, "is_exchange")?)?;
    Ok(Paid {
        partial: number(&part(session, payment, "partial_id")?)?,
        facts,
        undo: (!is_exchange).then(|| said("Unreconcile")),
        view: said("View"),
        opens: opens(session, payment)?,
    })
}

/// What is offered to pay an invoice with.
fn outstanding(session: &Session, of: &Value) -> R<Outstanding> {
    let all = part(session, of, OUTSTANDING)?;
    let own = part(session, of, "currency_id")?;
    let mut lines = Vec::new();
    for credit in parts(&part(session, &all, "content")?)? {
        let amount = Args::new().pos(part(session, &credit, "amount")?);
        lines.push(Credit {
            item: number(&part(session, &credit, "id")?)?,
            day: day(session, part(session, &credit, "date")?)?,
            name: of_field(session, &credit, "journal_name")?,
            memo: of_field(session, &credit, "move_ref")?,
            amount: text(&session.call(&own, "format", amount)?)?,
            opens: opens(session, &credit)?,
        });
    }
    let adds = i18n::text(CLIENT, &session.language(), "Add").unwrap_or("Add");
    Ok(Outstanding {
        caption: told(&part(session, &all, "title")?)?,
        adds: adds.to_owned(),
        lines,
    })
}

/// What somebody does with a payment of an invoice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Match {
    /// This journal item pays the invoice (`js_assign_outstanding_line`).
    Add(i32),
    /// This partial reconciliation is undone (`js_remove_outstanding_partial`).
    Undo(i32),
}

impl Match {
    /// The method that does it, and what it does it with.
    #[must_use]
    pub fn of(name: &str, with: i32) -> Option<Self> {
        match name {
            ASSIGN => Some(Self::Add(with)),
            REMOVE => Some(Self::Undo(with)),
            _ => None,
        }
    }

    pub(crate) fn with(self) -> i32 {
        match self {
            Self::Add(with) | Self::Undo(with) => with,
        }
    }

    /// Whether the move has it to do, which somebody else may have done since.
    fn is_there(self, session: &Session, of: &Value) -> R<bool> {
        let (all, key) = match self {
            Self::Add(_) => (OUTSTANDING, "id"),
            Self::Undo(_) => ("invoice_payments_widget", "partial_id"),
        };
        let all = part(session, of, all)?;
        if !ops::truth(&all)? {
            return Ok(false);
        }
        for one in parts(&part(session, &all, "content")?)? {
            let is_exchange = match self {
                Self::Add(_) => false,
                Self::Undo(_) => ops::truth(&part(session, &one, "is_exchange")?)?,
            };
            if !is_exchange && number(&part(session, &one, key)?)? == self.with() {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// Whether the move of the company has this to do for the user.
///
/// # Errors
///
/// As [`perform`](crate::perform).
pub fn can_match(
    tx: &mut Transaction<'_>,
    context: Context,
    company: i32,
    id: i32,
    what: Match,
) -> Result<bool, ActionError> {
    crate::within(tx, context, Some(company), &[], |session, _| {
        let of = session.found(company, id)?;
        // A draft offers nothing, although it knows of it.
        let views = session.records("ir.ui.view", &[]);
        let is_shown = |tab: Value| {
            let tab = parts(&tab)?;
            let [.., has_totals, has_outstanding] = &tab[..] else {
                return Err(wrong());
            };
            Ok(match what {
                Match::Add(_) => has_outstanding.truthy(),
                Match::Undo(_) => has_totals.truthy(),
            })
        };
        if session.ids(&of)?.is_empty() {
            return Ok(false);
        }
        let tabs = session.call(&views, "_move_lines", Args::new().pos(of.clone()))?;
        for tab in parts(&tabs)? {
            if is_shown(tab)? {
                return Ok(what.is_there(session, &of)?);
            }
        }
        Ok(false)
    })
}

/// What stands below the lines of an invoice, as `tax_totals.xml` and `account_payment.xml`
/// of Odoo's client have it. With `tells`, what is known of each payment too.
pub(crate) fn totals(session: &Session, of: &Value, tells: bool) -> R<Vec<Total>> {
    let language = session.language();
    let said = |text: &str| {
        let own = i18n::text(CLIENT, &language, text).unwrap_or(text);
        own.to_owned()
    };
    let part = |of: &Value, name: &str| part(session, of, name);
    let mut all = Vec::new();
    let mut add = |caption: String, currency: &Value, amount: Value, is_sum| -> R<()> {
        let amount = session.call(currency, "format", Args::new().pos(amount))?;
        all.push(Total {
            caption,
            amount: text(&amount)?,
            is_sum,
            paid: None,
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
    let all_paid = part(of, "invoice_payments_widget")?;
    let mut payments = Vec::new();
    if ops::truth(&all_paid)? {
        for payment in parts(&part(&all_paid, "content")?)? {
            let currency = number(&part(&payment, "currency_id")?)?;
            let currency = session.records("res.currency", &[currency]);
            let caption = if ops::truth(&part(&payment, "is_exchange")?)? {
                said("Exchange Difference")
            } else {
                let on = match ops::truth(&part(&payment, "is_refund")?)? {
                    true => said("Reversed on"),
                    false => said("Paid on"),
                };
                format!("{on} {}", day(session, part(&payment, "date")?)?)
            };
            add(caption, &currency, part(&payment, "amount")?, false)?;
            payments.push(payment);
        }
    }
    let residual = labels(session, crate::MOVE, &["amount_residual"])?;
    let residual = residual.into_iter().next().ok_or_else(wrong)?;
    let open = part(of, "amount_residual")?;
    add(residual.label.text, &own, open, true)?;
    if tells {
        // They stand before the last.
        let first = all.len() - 1 - payments.len();
        for (total, payment) in all[first..].iter_mut().zip(&payments) {
            total.paid = Some(paid(session, payment)?);
        }
    }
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
