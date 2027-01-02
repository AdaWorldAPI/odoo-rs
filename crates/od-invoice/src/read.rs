//! What a page shows of moves, payments and contacts: a list of them, the fields of one,
//! and the document of a move. Nothing is written, and all of it is read as the user of the
//! [`Context`], with Odoo's access rights and record rules.
//!
//! What is asked of them is asked by address ([`behaviour`](crate::behaviour)):
//! ON is the class with the records of it that were found, DO the arm. When a
//! page is asked for is the caller's business.

use postgres::Transaction;
use ruff_python_polyfill::{iter, ops, Args, Dict, Exc, Host, Value, R};
use serde_json::Value as Json;

use crate::behaviour::at;
use crate::buttons::{self, Button};
use crate::lines::{self, Tab};
use crate::menus::{self, Menu};
use crate::print;
use crate::{form, within, Context, Done, Session, MOVE, PARTNER, PAYMENT, PRODUCT};

/// Odoo's report of an invoice.
const REPORT: &str = "account.account_invoices";
/// And that of a payment.
const RECEIPT: &str = "account.report_payment_receipt";

/// A company that the user may work in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Company {
    pub id: i32,
    pub name: String,
}

/// A field, as the language of the user names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    pub name: String,
    pub text: String,
    pub kind: String,
}

/// A record: its id and what each field that was asked for shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: i32,
    pub values: Vec<String>,
}

/// Moves, in Odoo's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub labels: Vec<Label>,
    pub rows: Vec<Row>,
}

/// What stands for a move on paper, or for a payment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Invoice,
    Proforma,
    /// The electronic invoice in the format of the customer.
    Electronic,
    /// Of a payment, with what it paid.
    Receipt,
}

impl Kind {
    /// What it is of.
    #[must_use]
    pub fn model(self) -> &'static str {
        match self {
            Self::Receipt => PAYMENT,
            Self::Invoice | Self::Proforma | Self::Electronic => MOVE,
        }
    }
}

/// A document, with the name that Odoo gives the file of an electronic one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub name: String,
    pub content: String,
    /// What Odoo finds missing in an electronic one.
    pub missing: Vec<String>,
}

/// The companies of the user, the user's own one first.
pub fn companies(tx: &mut Transaction<'_>, user: i32) -> Result<Vec<Company>, postgres::Error> {
    let rows = tx.query(
        "SELECT c.id, c.name::text FROM res_company c
           JOIN res_company_users_rel r ON r.cid = c.id JOIN res_users u ON u.id = r.user_id
          WHERE u.id = $1 AND u.active AND c.active
          ORDER BY c.id <> u.company_id, c.sequence, c.name, c.id",
        &[&user],
    )?;
    let company = |row: &postgres::Row| Company {
        id: row.get(0),
        name: row.get(1),
    };
    Ok(rows.iter().map(company).collect())
}

/// The moves of a company that `domain` finds, and of each what `fields` show.
pub fn list(
    tx: &mut Transaction<'_>,
    context: Context,
    company: i32,
    domain: &Json,
    fields: &[&str],
    range: (u32, u32),
) -> Done<Listed> {
    within(tx, context, Some(company), &[], |session, _| {
        let fields: Vec<_> = fields.iter().map(|field| (*field, None)).collect();
        listed(session, &session.records(MOVE, &[]), domain, &fields, range)
    })
}

/// Of the model of `records`, in their context.
fn listed(
    session: &Session,
    records: &Value,
    domain: &Json,
    columns: &[(&str, Option<&(String, bool)>)],
    (offset, limit): (u32, u32),
) -> Done<Listed> {
    let found = Args::new()
        .pos(session.argument(domain)?)
        .kw("offset", Value::Int(offset.into()))
        .kw("limit", Value::Int(limit.into()));
    let found = session.search(records, found)?;
    let Value::Records(found) = &found else {
        return Err(unexpected("records", &found).into());
    };
    let fields: Vec<&str> = columns.iter().map(|(field, _)| *field).collect();
    let mut fields = labels(session, &found.model, &fields)?;
    for (of, (_, money)) in fields.iter_mut().zip(columns) {
        if let Some((currency, own_digits)) = money {
            of.as_money(currency, *own_digits);
        }
    }
    let row = |id: &i64| {
        let one = Value::records(&found.model, vec![*id], std::rc::Rc::clone(&found.env));
        shown(session, &one, &fields)
    };
    let rows = found.ids.iter().map(row).collect::<R<_>>()?;
    let labels = fields.into_iter().map(|of| of.label).collect();
    Ok(Listed { labels, rows })
}

/// What a page is asked for.
#[derive(Debug, Clone)]
pub struct Wanted {
    pub company: i32,
    /// Which list of Odoo's menu, by its name.
    pub menu: String,
    /// The names of the filters that somebody chose, or else those that it begins with.
    pub filters: Option<Vec<String>>,
    /// The text that somebody looks for, if any.
    pub search: String,
    /// The fields that may be columns: those of the list that are none of these are left out.
    pub columns: Vec<String>,
    /// From where, and how many.
    pub range: (u32, u32),
    /// One of them with its form: of a move with these fields, and of something else with
    /// those of Odoo's form that are among them.
    pub open: Option<i32>,
    pub form: Vec<String>,
    /// Whether the buttons of that one are wanted too.
    pub buttons: bool,
}

/// A page: a list, one of them, and what can be done with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The lists that the user has in Odoo's menu.
    pub menus: Vec<Menu>,
    pub listed: Listed,
    pub open: Option<Listed>,
    /// The form of one that is no move.
    pub form: Option<form::Page>,
    /// The tabs with the lines of that one.
    pub tabs: Vec<Tab>,
    pub buttons: Vec<Button>,
    /// Whether Odoo has an electronic invoice for the one that is open.
    pub electronic: bool,
    /// What Odoo's menu to print calls the receipt of the payment that is open.
    pub receipt: Option<String>,
    /// Whether the user may make moves, and change the one that is open.
    pub makes: bool,
    pub changes: bool,
}

/// Whether Odoo lets the user do this with such records.
fn may(session: &Session, records: &Value, what: &str) -> R<bool> {
    let asked = Args::new().pos(Value::str(what));
    ops::truth(&session.call(records, "has_access", asked)?)
}

/// Whether Odoo's menu to print a move has its electronic invoice: what
/// `account_edi_ubl_cii` asks in `get_extra_print_items` for `download_ubl`. A draft has
/// none: its file would be named after the number that it has not got yet.
///
/// The menu itself is not asked. For its other items it reads the files that hang on the
/// move, which are in Odoo's filestore, and a page needs none of them.
fn has_electronic(session: &Session, found: &Value) -> R<bool> {
    let of = |field: &str| ops::getitem(&session.ctx, found, &Value::str(field));
    if !matches!(of("state")?, Value::Str(state) if &*state == "posted") {
        return Ok(false);
    }
    if ops::truth(&of("ubl_cii_xml_id")?)? {
        return Ok(true);
    }
    let partner = of("commercial_partner_id")?;
    if !ops::truth(&partner)? {
        return Ok(false);
    }
    let company = Args::new().pos(of("company_id")?);
    let partner = session.call(&partner, "with_company", company)?;
    let format = session.act_at(&partner, at::PARTNER_FORMAT, Args::new())?;
    if !ops::truth(&format)? {
        return Ok(false);
    }
    let needs = session.act_at(found, at::MOVE_NEEDS_XML, Args::new().pos(format))?;
    ops::truth(&needs)
}

/// A page of moves, all in one session, and [`None`] where the user has no such list.
///
/// # Errors
///
/// As [`list`].
pub fn page(tx: &mut Transaction<'_>, context: Context, wanted: &Wanted) -> Done<Option<Page>> {
    within(tx, context, Some(wanted.company), &[], |session, _| {
        let menus = menus::of_session(session)?;
        let Some(menu) = menus.iter().find(|menu| menu.name == wanted.menu) else {
            return Ok(None);
        };
        let columns = menu.columns.iter();
        let columns: Vec<_> = columns
            .filter(|of| wanted.columns.contains(&of.field))
            .collect();
        let fields = columns.iter().map(|of| (&*of.field, of.money.as_ref()));
        let fields: Vec<_> = fields.collect();
        let domain = menu.finds(wanted.filters.as_deref(), &wanted.search, context.user);
        let records = session.records(&menu.model, &[]);
        let records = session.with_context(&records, &menu.context(session)?)?;
        let mut listed = listed(session, &records, &domain, &fields, wanted.range)?;
        // A list can call a field something else than its form does.
        for (label, column) in listed.labels.iter_mut().zip(columns) {
            label.text.clone_from(&column.caption);
        }
        let mut page = Page {
            listed,
            open: None,
            form: None,
            tabs: Vec::new(),
            buttons: Vec::new(),
            electronic: false,
            receipt: None,
            makes: false,
            changes: false,
            menus: Vec::new(),
        };
        let none = session.records(&menu.model, &[]);
        page.makes = wanted.buttons && menu.fills() && may(session, &none, "create")?;
        if menu.model == MOVE {
            open_move(session, menu, wanted, &mut page)?;
        } else if let Some(id) = wanted.open {
            open_other(session, menu, id, wanted, &mut page)?;
        }
        page.menus = menus;
        Ok(Some(page))
    })
}

/// Add the move that is open, and what the user may do here.
fn open_move(session: &Session, menu: &Menu, wanted: &Wanted, page: &mut Page) -> Done<()> {
    let none = session.records(MOVE, &[]);
    let Some(id) = wanted.open else { return Ok(()) };
    // One that the filters do not find any more, as after a button, stays open.
    let mut one = menu.domain.clone();
    if let Json::Array(all) = &mut one {
        all.push(serde_json::json!({ "tuple": ["id", "=", id] }));
    }
    let form: Vec<_> = wanted.form.iter().map(|field| (&**field, None)).collect();
    let one = listed(session, &none, &one, &form, (0, 1))?;
    if one.rows.is_empty() {
        return Ok(());
    }
    page.open = Some(one);
    let record = session.records(MOVE, &[id]);
    if wanted.buttons {
        page.buttons = buttons::of_session(session, &session.found(wanted.company, id)?)?;
    }
    page.tabs = lines::of_session(session, &record)?;
    page.electronic = has_electronic(session, &record)?;
    page.changes = wanted.buttons && may(session, &record, "write")?;
    Ok(())
}

/// Add the payment, the contact or the product that is open.
fn open_other(
    session: &Session,
    menu: &Menu,
    id: i32,
    wanted: &Wanted,
    page: &mut Page,
) -> Done<()> {
    let known = [PAYMENT, PARTNER, PRODUCT]
        .into_iter()
        .find(|known| *known == menu.model);
    let Some(model) = known else { return Ok(()) };
    let found = session.found_of(model, wanted.company, id)?;
    if session.ids(&found)?.is_empty() {
        return Ok(());
    }
    let mut form = form::look(session, model, id)?;
    let may_see = |name: &String| wanted.form.contains(name);
    form.head.retain(|field| may_see(&field.name));
    form.lists.retain(|list| may_see(&list.name));
    for (_, fields) in &mut form.more {
        fields.retain(|field| may_see(&field.name));
    }
    form.more.retain(|(_, fields)| !fields.is_empty());
    page.form = Some(form);
    if model == PAYMENT {
        let name = ops::getitem(
            &session.ctx,
            &report(session, RECEIPT)?,
            &Value::str("name"),
        )?;
        page.receipt = Some(text(&name)?);
    }
    if wanted.buttons {
        page.buttons = buttons::of_session(session, &found)?;
        page.changes = menu.fills() && may(session, &found, "write")?;
    }
    Ok(())
}

/// Whether the user may change this record in the company, or make one of its model. One that they may
/// not see they cannot change either.
///
/// # Errors
///
/// As [`list`].
pub fn fills(
    tx: &mut Transaction<'_>,
    context: Context,
    company: i32,
    (model, id): (&str, Option<i32>),
) -> Done<bool> {
    within(tx, context, Some(company), &[], |session, _| {
        let Some(id) = id else {
            return Ok(may(session, &session.records(model, &[]), "create")?);
        };
        let found = session.found_of(model, company, id)?;
        Ok(!session.ids(&found)?.is_empty() && may(session, &found, "write")?)
    })
}

/// Odoo's report of this name.
fn report(session: &Session, name: &str) -> R {
    let reports = session.records("ir.actions.report", &[]);
    session.call(&reports, "_get_report", Args::new().pos(Value::str(name)))
}

/// What a report makes of a record.
fn rendered(session: &Session, report: Value, id: i32, data: Dict) -> R<String> {
    let asked = Args::new()
        .kw("report_ref", report)
        .kw("docids", Value::list(vec![Value::Int(id.into())]))
        .kw("data", Value::dict(data));
    let reports = session.records("ir.actions.report", &[]);
    match session.call(&reports, "_render_qweb_html", asked)? {
        Value::Tuple(parts) => text(parts.first().unwrap_or(&Value::None)),
        given => Err(unexpected("a report", &given)),
    }
}

/// The record that a document of this kind is of, if the user may see it there.
fn on_paper(
    session: &Session,
    check: &dyn Fn(&[i32]) -> Done<()>,
    (company, id, kind): (i32, i32, Kind),
) -> Done<Option<Value>> {
    let found = session.found_of(kind.model(), company, id)?;
    if session.ids(&found)?.is_empty() {
        return Ok(None);
    }
    if kind == Kind::Receipt {
        // It tells of these too.
        for name in ["reconciled_invoice_ids", "reconciled_bill_ids"] {
            let moves = ops::getitem(&session.ctx, &found, &Value::str(name))?;
            check(&session.ids(&moves)?)?;
        }
    } else {
        check(&[id])?;
    }
    Ok(Some(found))
}

/// The document of a move of the company or of a payment, and [`None`] where the user may
/// see no such one, or where it has no electronic one.
pub fn document(
    tx: &mut Transaction<'_>,
    context: Context,
    company: i32,
    id: i32,
    kind: Kind,
) -> Done<Option<Document>> {
    within(tx, context, Some(company), &[], |session, check| {
        let Some(found) = on_paper(session, check, (company, id, kind))? else {
            return Ok(None);
        };
        let mut data = Dict::default();
        let name = match kind {
            Kind::Electronic => {
                if !has_electronic(session, &found)? {
                    return Ok(None);
                }
                let asked = Args::new()
                    .kw("filetype", Value::str("ubl"))
                    .kw("allow_fallback", Value::Bool(true));
                let given = session.act_at(&found, at::MOVE_ELECTRONIC, asked)?;
                return Ok(electronic(&given)?);
            }
            Kind::Receipt => RECEIPT,
            Kind::Invoice | Kind::Proforma => {
                let proforma = Value::Bool(kind == Kind::Proforma);
                data.insert(Value::str("proforma"), proforma)?;
                REPORT
            }
        };
        Ok(Some(Document {
            name: String::new(),
            content: rendered(session, Value::str(name), id, data)?,
            missing: Vec::new(),
        }))
    })
}

/// A PDF, with the name that Odoo gives its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Printed {
    pub name: String,
    pub content: Vec<u8>,
}

/// The document of a move as Odoo's button prints it: of the report that is the
/// journal's or the customer's, or else Odoo's. Or the receipt of a payment, as the menu
/// prints it. [`None`] as for [`document`], for an entry, of which Odoo prints nothing, and
/// for what is no paper.
///
/// # Errors
///
/// As [`document`], and what of the document cannot be printed.
pub fn printed(
    tx: &mut Transaction<'_>,
    context: Context,
    company: i32,
    id: i32,
    kind: Kind,
) -> Done<Option<Printed>> {
    within(tx, context, Some(company), &[], |session, check| {
        let Some(found) = on_paper(session, check, (company, id, kind))? else {
            return Ok(None);
        };
        let mut data = Dict::default();
        data.insert(Value::str("report_type"), Value::str("pdf"))?;
        let report = match kind {
            Kind::Electronic => return Ok(None),
            Kind::Receipt => report(session, RECEIPT)?,
            Kind::Invoice | Kind::Proforma => {
                let receipts = Args::new().kw("include_receipts", Value::Bool(true));
                if !session.call(&found, "is_invoice", receipts)?.truthy() {
                    return Ok(None);
                }
                let proforma = Value::Bool(kind == Kind::Proforma);
                data.insert(Value::str("proforma"), proforma)?;
                let send = session.records("account.move.send", &[]);
                let given = Args::new().pos(found.clone());
                session.call(&send, "_get_default_pdf_report_id", given)?
            }
        };
        let html = rendered(session, report.clone(), id, data)?;
        let format = session.call(&report, "get_paperformat", Args::new())?;
        let paper = crate::files::paper(&session.ctx, &format)?;
        let name = match kind {
            // It says nothing of its file, and Odoo's server takes its own name.
            Kind::Receipt | Kind::Electronic => {
                let name = ops::getitem(&session.ctx, &report, &Value::str("name"))?;
                format!("{}.pdf", text(&name)?)
            }
            Kind::Proforma => {
                let method = "_get_invoice_proforma_pdf_report_filename";
                text(&session.call(&found, method, Args::new())?)?
            }
            Kind::Invoice => {
                let of = Args::new().kw("report", report);
                text(&session.call(&found, "_get_invoice_report_filename", of)?)?
            }
        };
        let content = print::pdf(&html, &paper).map_err(Exc::not_lowered)?;
        Ok(Some(Printed { name, content }))
    })
}

/// What Odoo's `fields_get` says of the fields, in the language of the user.
pub(crate) fn labels(session: &Session, model: &str, fields: &[&str]) -> R<Vec<Named>> {
    let all = |of: &[&str]| Value::list(of.iter().map(|name| Value::str(*name)).collect());
    let asked = Args::new().pos(all(fields)).pos(all(&[
        "type",
        "string",
        "selection",
        "currency_field",
        "digits",
        "min_display_digits",
    ]));
    let said = session.call(&session.records(model, &[]), "fields_get", asked)?;
    let Value::Dict(said) = &said else {
        return Err(unexpected("a description", &said));
    };
    let said = said.borrow();
    let one = |name: &&str| {
        let Some(Value::Dict(of)) = said.get(&Value::str(*name)) else {
            // A field whose groups the user is not in is not described.
            return Err(Exc::not_lowered(format!("the field {name}")));
        };
        let of = of.borrow();
        let part = |what| match of.get(&Value::str(what)) {
            Some(value) if !value.is_none() => text(value),
            _ => Ok(String::new()),
        };
        let label = Label {
            name: (*name).to_owned(),
            text: part("string")?,
            kind: part("type")?,
        };
        let own = |attribute| {
            let store = &session.store;
            store.field_own(&session.ctx, model, name, attribute)
        };
        let mut choices = Vec::new();
        if let Some(all) = of.get(&Value::str("selection")).filter(|v| !v.is_none()) {
            for choice in iter(all)?.collect()? {
                let Value::Tuple(pair) = &choice else {
                    return Err(unexpected("a choice", &choice));
                };
                if let [key, label] = &pair[..] {
                    choices.push((text(key)?, text(label)?));
                }
            }
        }
        Ok(Named {
            label,
            choices,
            currency: part("currency_field")?,
            comodel: match own("comodel_name")? {
                Some(Value::Str(model)) => model.to_string(),
                _ => String::new(),
            },
            readonly: own("readonly")?.is_some_and(|is| is.truthy()),
            digits: match of.get(&Value::str("digits")) {
                Some(Value::Tuple(digits)) => digits.last().and_then(count),
                _ => None,
            },
            at_least: of.get(&Value::str("min_display_digits")).and_then(count),
            own_digits: false,
        })
    };
    fields.iter().map(one).collect()
}

/// A field with what it can be and the field that has its currency.
pub(crate) struct Named {
    pub label: Label,
    pub choices: Vec<(String, String)>,
    pub currency: String,
    /// The model that a relation leads to.
    pub comodel: String,
    pub readonly: bool,
    /// How many digits a number has after its point, or how many at least.
    digits: Option<usize>,
    at_least: Option<usize>,
    /// Whether an amount keeps these, and has not those of its currency.
    own_digits: bool,
}

fn count(of: &Value) -> Option<usize> {
    match of {
        Value::Int(of) => usize::try_from(*of).ok(),
        _ => None,
    }
}

impl Named {
    /// A view shows this number as an amount in the currency of that field.
    pub(crate) fn as_money(&mut self, currency: &str, own_digits: bool) {
        "monetary".clone_into(&mut self.label.kind);
        currency.clone_into(&mut self.currency);
        self.own_digits = own_digits;
    }

    /// A number as `formatFloat` of Odoo's client has it: with the digits of the field, or
    /// as many as it takes, up to six. A half goes away from zero, which `formatLang` does
    /// not do by itself.
    fn number(&self, session: &Session, value: f64) -> R<String> {
        let before = match value.abs() {
            0.0 => 1,
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            value => (value.log10().floor() as i64 + 1).max(0) as usize,
        };
        let most = match (self.digits, self.at_least) {
            (Some(digits), _) => digits,
            (None, Some(1..)) => 6,
            _ => 2,
        };
        let most = most.min(14usize.saturating_sub(before));
        let at_least = self.at_least.filter(|digits| *digits > 0).unwrap_or(most);
        let digits = |of: usize| Value::Int(i64::try_from(of).unwrap_or(0));
        let asked = Args::new()
            .pos(Value::Float(value))
            .kw("precision_digits", digits(most))
            .kw("rounding_method", Value::str("HALF-UP"));
        let rounded = od_generated::odoo_tools_float_utils__float_round(&session.ctx, asked)?;
        let Value::Float(value) = rounded else {
            return Err(unexpected("a number", &rounded));
        };
        let shown = format!("{value:.most$}");
        let needed = shown
            .split_once('.')
            .map_or(0, |(_, part)| part.trim_end_matches('0').len());
        let asked = Args::new()
            .pos(Value::Env(session.store.env()))
            .pos(rounded)
            .pos(digits(needed.max(at_least)));
        text(&od_generated::odoo_tools_misc__formatLang(
            &session.ctx,
            asked,
        )?)
    }
}

/// What a field of a record shows.
pub(crate) fn show(session: &Session, record: &Value, of: &Named) -> R<String> {
    let value = ops::getitem(&session.ctx, record, &Value::str(&*of.label.name))?;
    let currency = || ops::getitem(&session.ctx, record, &Value::str(&*of.currency));
    show_value(session, &value, of, currency)
}

/// What a field shows that has this value, an amount in this currency.
pub(crate) fn show_value(
    session: &Session,
    value: &Value,
    of: &Named,
    currency: impl FnOnce() -> R,
) -> R<String> {
    Ok(match value {
        Value::None | Value::Bool(false) => String::new(),
        Value::Bool(true) => "✓".to_owned(),
        Value::Records(of) if of.ids.is_empty() => String::new(),
        Value::Records(of) => {
            let one = |id: &i64| {
                let one = Value::records(&of.model, vec![*id], std::rc::Rc::clone(&of.env));
                text(&ops::attr(&session.ctx, &one, "display_name")?)
            };
            of.ids.iter().map(one).collect::<R<Vec<_>>>()?.join(", ")
        }
        Value::Float(number) if of.label.kind == "monetary" => {
            let currency = currency()?;
            match ops::truth(&currency)? {
                true if of.own_digits => {
                    // As `formatCurrency` of Odoo's client has it.
                    let part = |name| text(&ops::attr(&session.ctx, &currency, name)?);
                    let (amount, symbol) = (of.number(session, *number)?, part("symbol")?);
                    match &*part("position")? {
                        "after" => format!("{amount}\u{a0}{symbol}"),
                        _ => format!("{symbol}\u{a0}{amount}"),
                    }
                }
                true => {
                    let amount = Args::new().pos(value.clone());
                    text(&session.call(&currency, "format", amount)?)?
                }
                false => ruff_python_polyfill::format::str(value),
            }
        }
        Value::Float(number) => of.number(session, *number)?,
        Value::Date(_) => {
            // As the language of the user writes it.
            let env = Value::Env(session.store.env());
            let asked = Args::new().pos(env).pos(value.clone());
            text(&od_generated::odoo_tools_misc__format_date(
                &session.ctx,
                asked,
            )?)?
        }
        Value::DateTime(_) => {
            // The same, on the clock of the user.
            let env = Value::Env(session.store.env());
            let asked = Args::new().pos(env).pos(value.clone());
            text(&od_generated::odoo_tools_misc__format_datetime(
                &session.ctx,
                asked,
            )?)?
        }
        Value::Str(key) if !of.choices.is_empty() => {
            let chosen = of.choices.iter().find(|(known, _)| **known == **key);
            chosen.map_or_else(|| key.to_string(), |(_, label)| label.clone())
        }
        value => ruff_python_polyfill::format::str(value),
    })
}

fn shown(session: &Session, record: &Value, fields: &[Named]) -> R<Row> {
    let ids = session.ids(record)?;
    let values = fields.iter().map(|of| show(session, record, of));
    Ok(Row {
        id: ids.first().copied().unwrap_or_default(),
        values: values.collect::<R<_>>()?,
    })
}

fn electronic(given: &Value) -> R<Option<Document>> {
    if given.is_none() {
        return Ok(None);
    }
    let Value::Dict(given) = given else {
        return Err(unexpected("a file", given));
    };
    let given = given.borrow();
    let of = |name| given.get(&Value::str(name)).cloned().unwrap_or(Value::None);
    let (name, content, errors) = (of("filename"), of("content"), of("errors"));
    let missing = match &errors {
        Value::None => Vec::new(),
        errors => {
            let mut all = iter(errors)?.collect()?;
            all.retain(|e| !e.is_none());
            all.iter().map(text).collect::<R<_>>()?
        }
    };
    Ok(Some(Document {
        name: text(&name)?,
        content: text(&content)?,
        missing,
    }))
}

fn unexpected(what: &str, given: &Value) -> Exc {
    Exc::not_lowered(format!("{what} that is {given:?}"))
}

/// A text or the UTF-8 of a file.
pub(crate) fn text(value: &Value) -> R<String> {
    match value {
        Value::Str(text) | Value::Markup(text) => Ok(text.to_string()),
        Value::Bytes(bytes) => String::from_utf8(bytes.to_vec())
            .map_err(|e| Exc::not_lowered(format!("a document that is no UTF-8: {e}"))),
        other => Err(unexpected("a text", other)),
    }
}
