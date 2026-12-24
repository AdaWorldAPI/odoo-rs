//! Invoices as Odoo keeps them.
//!
//! A user gives an invoice its lines; Odoo adds the tax, discount, rounding,
//! early payment and payment term lines, and keeps them right through every
//! later change. That logic is Odoo's own, compiled into `od_generated`. What
//! is written here is the frame around it, which the compiler does not take:
//! `create` and `write` of a move and of a journal item, and the order in which
//! `_sync_dynamic_lines` stacks the context managers.

pub mod pg;
mod reconcile;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use od_orm::{Registry, Setup, Store};
use od_posting::sequence::{deduce_reset, is_supported, split, FiscalYearEnd, Format, Reset};
use ruff_python_polyfill::{func, iter, ops, Args, Ctx, Date, Dict, Env, Exc, Records, Value, R};

const MOVE: &str = "account.move";
const LINE: &str = "account.move.line";
/// The note of a company with exceptions to its lock dates.
const EXCEPTIONS: &str = "exceptions";
/// The note, on id 0, of the last day whose moves need not fit their number.
const UNCHECKED: &str = "unchecked";
/// The note of the plan of projects, on id 0.
const PROJECTS: &str = "projects";
/// The note of a move that a user changes, and not posting.
const BY_HAND: &str = "by hand";
/// Fields of a journal item that a closed period fixes, and whether a tax
/// return does as well.
const CLOSED: &[(&str, bool)] = &[
    ("account_id", false),
    ("amount_currency", false),
    ("balance", true),
    ("currency_id", false),
    ("journal_id", false),
    ("partner_id", false),
    ("tax_ids", true),
    ("tax_line_id", true),
    ("tax_tag_ids", true),
];
/// Fields that nobody writes on a posted move.
const NOT_ONCE_POSTED: &[&str] = &[
    "currency_id",
    "date",
    "fiscal_position_id",
    "invoice_cash_rounding_id",
    "invoice_date",
    "invoice_line_ids",
    "invoice_payment_term_id",
    "line_ids",
    "partner_id",
];
/// The note of a move whose name was computed.
const RENUMBERED: &str = "renumbered";
/// The note of a move that leaves its place among the numbers of its journal.
/// Whether it gives up its number as well.
const LEAVING: &str = "leaving";
/// The note, on id 0, of the last number a rule asked for, or of the move whose
/// payment reference it asked for.
const WANTED: &str = "wanted";
/// The note, on id 0, of what was found of these so far.
const NUMBERS: &str = "numbers";

/// The fields of the models an invoice touches, as Odoo's registry has them.
const FIELDS: &str = include_str!("../../../harvest/registry/fields.tsv");
/// And the order of their records.
const MODELS: &str = include_str!("../../../harvest/registry/models.tsv");
/// And what is checked after which field changed.
const CHECKS: &str = include_str!("../../../harvest/registry/constraints.tsv");

/// Drafts in a store of records.
///
/// A change is made step by step and not undone when one fails. After an error
/// from `create` or `write` the records are of no use, and every later change
/// is an error too: start again from what was loaded.
pub struct Invoices {
    pub store: Store,
    pub ctx: Ctx,
    failed: Cell<bool>,
}

/// A command on an invoice line.
#[derive(Debug, Clone)]
pub enum Change {
    Create(Value),
    Update(i64, Value),
    Delete(i64),
}

fn none(_: &Store, _: &Ctx, _: &Records, _: Args) -> R {
    Ok(Value::None)
}

fn no_ids(_: &Store, _: &Ctx, _: &Records, _: Args) -> R {
    Ok(Value::list(Vec::new()))
}

/// Whether a move's name fits its date (`sequence.mixin._sequence_matches_date`).
fn name_fits(_: &Store, ctx: &Ctx, moves: &Records, _: Args) -> R {
    let one = Value::Records(Rc::new(moves.clone()));
    let read = |of: &Value, name: &str| ops::getitem(ctx, of, &Value::str(name));
    let (Value::Str(name), Value::Date(date)) = (read(&one, "name")?, read(&one, "date")?) else {
        return Ok(Value::Bool(true));
    };
    if name.is_empty() {
        return Ok(Value::Bool(true));
    }
    let company = read(&one, "company_id")?;
    let end = (
        read(&company, "fiscalyear_last_month")?,
        read(&company, "fiscalyear_last_day")?,
    );
    let (month, day) = match &end {
        (Value::Str(month), Value::Int(day)) => (month.parse().ok(), u32::try_from(*day).ok()),
        _ => (None, None),
    };
    let (Some(month), Some(day), Ok(date)) = (month, day, date.to_string().parse()) else {
        return Err(Exc::type_error("the end of a fiscal year"));
    };
    supported(&name)?;
    let fits = Format::parse(&name).matches_date(date, FiscalYearEnd { month, day });
    Ok(Value::Bool(fits))
}

/// `sequence.mixin._constrains_date_sequence`: the number of a posted move
/// says when it is.
fn dated_as_numbered(store: &Store, ctx: &Ctx, moves: &Records, args: Args) -> R {
    let one = Value::Records(Rc::new(moves.clone()));
    let read = |name: &str| ops::getitem(ctx, &one, &Value::str(name));
    let Value::Date(date) = read("date")? else {
        return Ok(Value::None);
    };
    let unchecked = match store.noted(UNCHECKED, 0) {
        Some(Value::Date(day)) => date <= day,
        _ => false,
    };
    if unchecked
        || !read("state")?.py_eq(&Value::str("posted"))
        || read("quick_edit_mode")?.truthy()
        || name_fits(store, ctx, moves, args)?.truthy()
    {
        return Ok(Value::None);
    }
    let Value::Str(name) = read("name")? else {
        return Ok(Value::None);
    };
    let what = format!(
        "The Date ({}) you've entered isn't aligned with the existing sequence number ({name}). Clear the sequence number to proceed.\n\
         To maintain date-based sequences, select entries and use the resequence option from the actions menu, available in developer mode.",
        shown(date)
    );
    Err(refused("ValidationError", &what))
}

/// A date as an English user reads it.
fn shown(date: Date) -> String {
    let date = date.to_string();
    format!("{}/{}/{}", &date[5..7], &date[8..], &date[..4])
}

fn supported(number: &str) -> R<()> {
    if is_supported(number) {
        return Ok(());
    }
    Err(Exc::not_lowered(format!(
        "the format of the number {number}"
    )))
}

/// Whether numbers are missing around a move is written once the move is:
/// `pg` looks for the note.
fn gap_later(store: &Store, _: &Ctx, moves: &Records, _: Args) -> R {
    for id in moves.ids.iter() {
        store.note(RENUMBERED, *id, Value::Bool(true));
    }
    Ok(Value::None)
}

/// `sequence.mixin._compute_split_sequence`.
fn split_name(_: &Store, ctx: &Ctx, moves: &Records, _: Args) -> R {
    let one = Value::Records(Rc::new(moves.clone()));
    let (prefix, number) = match ops::getitem(ctx, &one, &Value::str("name"))? {
        Value::Str(name) => {
            supported(&name)?;
            split(&name)
        }
        _ => (String::new(), 0),
    };
    ops::setitem(ctx, &one, Value::str("sequence_prefix"), Value::str(prefix))?;
    let number = Value::Int(number.into());
    ops::setitem(ctx, &one, Value::str("sequence_number"), number)?;
    Ok(Value::None)
}

/// `res.company._format_lock_dates`: what a refusal says of the lock dates.
fn lock_dates(_: &Store, _: &Ctx, _: &Records, args: Args) -> R {
    let mut all = Vec::new();
    for lock in iter(args.pos.first().unwrap_or(&Value::None))?.collect()? {
        let parts = iter(&lock)?.collect()?;
        let [Value::Date(date), Value::Str(field)] = &*parts else {
            return Err(Exc::type_error("a lock date and its field"));
        };
        let label = match &**field {
            "fiscalyear_lock_date" => "Global Lock Date",
            "tax_lock_date" => "Tax Return Lock Date",
            "sale_lock_date" => "Sales Lock Date",
            "purchase_lock_date" => "Purchase Lock date",
            "hard_lock_date" => "Hard Lock Date",
            other => return Err(Exc::not_lowered(format!("the lock date {other}"))),
        };
        all.push((date.to_string(), format!("{label} ({})", shown(*date))));
    }
    all.sort();
    let all: Vec<String> = all.into_iter().map(|(_, text)| text).collect();
    Ok(Value::str(match &*all {
        [] => String::new(),
        [one] => one.clone(),
        [one, two] => format!("{one} and {two}"),
        [most @ .., last] => format!("{}, and {last}", most.join(", ")),
    }))
}

/// The last number before a move, which only the database knows: `pg` notes
/// those that were asked for, and starts again.
fn last_number(store: &Store, ctx: &Ctx, moves: &Records, args: Args) -> R {
    let one = Value::Records(Rc::new(moves.clone()));
    let read = |name: &str| ops::getitem(ctx, &one, &Value::str(name));
    let (Value::Records(journal), date @ Value::Date(_)) = (read("journal_id")?, read("date")?)
    else {
        return Ok(Value::None);
    };
    let Some(journal) = journal.ids.first() else {
        return Ok(Value::None);
    };
    let relaxed = args
        .kw
        .iter()
        .any(|(name, v)| &**name == "relaxed" && v.truthy());
    let kind = read("move_type")?;
    let refund = ["out_refund", "in_refund"]
        .iter()
        .any(|k| kind.py_eq(&Value::str(*k)));
    let wanted = Value::tuple(vec![
        Value::Int(*journal),
        date,
        Value::Bool(refund),
        Value::Bool(relaxed),
    ]);
    let known = store.noted(NUMBERS, 0);
    if let Some(number) = known.and_then(|k| k.with_dict(|d| d.get(&wanted).cloned())) {
        return Ok(number);
    }
    store.note(WANTED, 0, wanted);
    Err(Exc::not_lowered(format!(
        "the last number of journal {journal}"
    )))
}

/// What a customer is asked to pay a posted invoice with. The journal decides
/// how it is written, by rules of the database's host.
fn computed_reference(store: &Store, _: &Ctx, moves: &Records, _: Args) -> R {
    let [id] = *moves.ids else {
        return Err(Exc::type_error("a reference is that of one move"));
    };
    let known = store.noted(NUMBERS, 0);
    if let Some(found) = known.and_then(|k| k.with_dict(|d| d.get(&Value::Int(id)).cloned())) {
        return Ok(found);
    }
    store.note(WANTED, 0, Value::Int(id));
    Err(Exc::not_lowered("the payment reference of an invoice"))
}

/// When the numbers of this format start again.
fn reset_of(number: &Value) -> R {
    let number = match number {
        Value::Str(number) => number,
        // No number is one that never starts again.
        _ => return Ok(Value::str("never")),
    };
    supported(number)?;
    Ok(Value::str(match deduce_reset(number) {
        Reset::YearRangeMonth => "year_range_month",
        Reset::Month => "month",
        Reset::YearRange => "year_range",
        Reset::Year => "year",
        Reset::Never => "never",
    }))
}

/// `_deduce_sequence_number_reset(name)`.
fn number_reset(_: &Store, _: &Ctx, _: &Records, args: Args) -> R {
    reset_of(args.pos.first().unwrap_or(&Value::None))
}

/// The exception to a lock date of a company that applies to the user.
fn lock_exception(store: &Store, _: &Ctx, records: &Records, args: Args) -> R {
    // The domain names the company last.
    let company = match args.pos.first().map(iter) {
        Some(domain) => match domain?.collect()?.last() {
            Some(leaf) => iter(leaf)?.collect()?.pop(),
            None => None,
        },
        None => None,
    };
    let Some(Value::Int(company)) = company else {
        return Err(Exc::type_error("a lock exception of no company"));
    };
    match store.noted(EXCEPTIONS, company) {
        Some(some) if !some.truthy() => Ok(Value::Records(Rc::new(records.clone()))),
        _ => Err(Exc::not_lowered(format!(
            "an exception to a lock date of company {company}"
        ))),
    }
}

/// `account.analytic.plan._get_all_plans()`: that of projects, and the others.
fn plans(store: &Store, ctx: &Ctx, plans: &Records, _: Args) -> R {
    let Some(Value::Int(projects)) = store.noted(PROJECTS, 0) else {
        return Err(Exc::not_lowered("the analytic plan of projects"));
    };
    let of = |ids| Value::records(&plans.model, ids, Rc::clone(&plans.env));
    let mut others = Vec::new();
    for id in store.ids(&plans.model) {
        let parent = ops::getitem(ctx, &of(vec![id]), &Value::str("parent_id"))?;
        if id != projects && !parent.truthy() {
            others.push(id);
        }
    }
    Ok(Value::tuple(vec![of(vec![projects]), of(others)]))
}

/// Whether the matching number of journal items fits: here only reconciling
/// gives one.
fn unmatched(_: &Store, ctx: &Ctx, lines: &Records, _: Args) -> R {
    let lines = Value::Records(Rc::new(lines.clone()));
    let has = |name: &str| ops::getitem(ctx, &lines, &Value::str(name)).map(|v| v.truthy());
    if has("matching_number")? && !has("matched_debit_ids")? && !has("matched_credit_ids")? {
        return Err(Exc::not_lowered(
            "a matching number without a reconciliation",
        ));
    }
    Ok(Value::None)
}

/// What the analytic distribution models give a line: nothing without models.
fn distribution(store: &Store, _: &Ctx, _: &Records, _: Args) -> R {
    if store.ids("account.analytic.distribution.model").is_empty() {
        Ok(Value::dict(Dict::default()))
    } else {
        Err(Exc::not_lowered("an analytic distribution model"))
    }
}

/// The branches of a company its user may use: a company has none here.
fn itself(_: &Store, _: &Ctx, records: &Records, _: Args) -> R {
    Ok(Value::Records(Rc::new(records.clone())))
}

/// Whether a user is one of the company's own, not of its portal.
fn internal(_: &Store, ctx: &Ctx, users: &Records, _: Args) -> R {
    let users = Value::Records(Rc::new(users.clone()));
    let share = ops::getitem(ctx, &users, &Value::str("share"))?;
    Ok(Value::Bool(!share.truthy()))
}

/// Which of a product's suppliers apply. The lines Odoo adds have no product.
fn suppliers(_: &Store, _: &Ctx, records: &Records, _: Args) -> R {
    if records.ids.is_empty() {
        Ok(Value::Records(Rc::new(records.clone())))
    } else {
        Err(Exc::not_lowered("the supplier of a product"))
    }
}

/// `res.currency._get_rates(company, date)`: for each currency the rate of the
/// latest day up to `date`, or else of the earliest day; a rate of the company
/// before one of no company.
fn rates(store: &Store, ctx: &Ctx, currencies: &Records, args: Args) -> R {
    let [Value::Records(company), day] = &*args.pos else {
        return Err(Exc::type_error("_get_rates() takes a company and a date"));
    };
    let day = match day {
        Value::Str(s) => Date::parse(s)?,
        Value::Date(d) => *d,
        _ => return Err(Exc::type_error("_get_rates() takes a date")),
    };
    let field = |id: i64, name: &str| {
        let rate = Value::records("res.currency.rate", vec![id], Rc::clone(&currencies.env));
        ops::getitem(ctx, &rate, &Value::str(name))
    };
    let first = |value: &Value| match value {
        Value::Records(r) => r.ids.first().copied(),
        _ => None,
    };
    let mut out = Dict::default();
    for currency in currencies.ids.iter() {
        let mut known = Vec::new();
        for id in store.ids("res.currency.rate") {
            let owner = first(&field(id, "company_id")?);
            if first(&field(id, "currency_id")?) != Some(*currency)
                || !(owner.is_none() || owner == company.ids.first().copied())
            {
                continue;
            }
            let Value::Date(name) = field(id, "name")? else {
                return Err(Exc::type_error("a rate without its day"));
            };
            known.push((owner.is_none(), name, field(id, "rate")?));
        }
        let latest = known
            .iter()
            .filter(|(_, name, _)| *name <= day)
            .min_by_key(|(shared, name, _)| (*shared, std::cmp::Reverse(*name)));
        let rate = latest.or_else(|| {
            known
                .iter()
                .min_by_key(|(shared, name, _)| (*shared, *name))
        });
        out.insert(
            Value::Int(*currency),
            rate.map_or(Value::Float(1.0), |(.., rate)| rate.clone()),
        )?;
    }
    Ok(Value::dict(out))
}

/// The candidates for the account of a payment term line: the one its move
/// already uses, and the company's first receivable and payable account.
fn term_accounts(store: &Store, ctx: &Ctx, parameters: &Value) -> R<Vec<Value>> {
    let env = Rc::new(Env::default());
    let ids = |name: &str| -> R<Vec<Value>> {
        iter(&ops::getitem(ctx, parameters, &Value::str(name))?)?.collect()
    };
    let row = |model: &str, id: &Value, kind: Value, account: Value| {
        Value::tuple(vec![Value::str(model), id.clone(), kind, account])
    };
    let field = |model: &str, id: i64, name: &str| {
        ops::getitem(
            ctx,
            &Value::records(model, vec![id], Rc::clone(&env)),
            &Value::str(name),
        )
    };
    let is = |value: &Value, id: &Value| matches!((value, id), (Value::Records(r), Value::Int(id)) if r.ids.first() == Some(id));
    let account_id = |value: &Value| ops::attr(ctx, value, "id");
    let mut rows = Vec::new();
    let current = ids("current_ids")?;
    for of in ids("move_ids")? {
        for line in store.ids(LINE) {
            if current.iter().any(|c| c.py_eq(&Value::Int(line)))
                || !is(&field(LINE, line, "move_id")?, &of)
                || !field(LINE, line, "display_type")?.py_eq(&Value::str("payment_term"))
            {
                continue;
            }
            rows.push(row(
                MOVE,
                &of,
                Value::None,
                account_id(&field(LINE, line, "account_id")?)?,
            ));
            break;
        }
    }
    for company in ids("company_ids")? {
        for kind in ["asset_receivable", "liability_payable"] {
            for account in store.ids("account.account") {
                if field("account.account", account, "active")?.truthy()
                    && field("account.account", account, "account_type")?.py_eq(&Value::str(kind))
                {
                    rows.push(row(
                        "res.company",
                        &company,
                        Value::str(kind),
                        Value::Int(account),
                    ));
                    break;
                }
            }
        }
    }
    Ok(rows)
}

/// `{'records': records}`, which the context managers read again after the body.
fn container(records: &Value) -> R {
    let mut dict = Dict::default();
    dict.insert(Value::str("records"), records.clone())?;
    Ok(Value::dict(dict))
}

fn names(values: &Value) -> R<Vec<Rc<str>>> {
    iter(values)?
        .collect()?
        .into_iter()
        .map(|name| match name {
            Value::Str(name) => Ok(name),
            _ => Err(Exc::type_error("a field name must be a string")),
        })
        .collect()
}

/// `with lines._sync_invoice(container): body`.
fn sync_line_amounts(
    ctx: &Ctx,
    lines: &Value,
    container: &Value,
    body: impl Fn() -> R<()> + 'static,
) -> R<()> {
    let body = func("with", move |_, _| body().map(|()| Value::None));
    ops::call_method(
        ctx,
        lines,
        "_sync_invoice",
        Args::new().pos(container.clone()).kw("yield", body),
    )
    .map(|_| ())
}

/// What `create` and `write` make of the values of a journal item: a balance of
/// debit and credit, and in `analytic.mixin` rounded percentages.
fn sanitized(ctx: &Ctx, lines: &Records, values: &Value) -> R {
    let of = |model: &str| Value::records(model, Vec::new(), Rc::clone(&lines.env));
    let args = Args::new().pos(Value::str("Percentage Analytic"));
    let digits = ops::call_method(ctx, &of("decimal.precision"), "precision_get", args)?;
    let mut copy = Dict::default();
    ops::update(&mut copy, values)?;
    let own = Args::new().pos(Value::dict(copy));
    let values = ops::call_method(ctx, &of(LINE), "_sanitize_vals", own)?;
    let mut copy = Dict::default();
    ops::update(&mut copy, &values)?;
    ops::call_method(
        ctx,
        &of("analytic.mixin"),
        "_sanitize_values",
        Args::new().pos(Value::dict(copy)).pos(digits),
    )
}

/// `decimal.precision.precision_get(name)`.
fn precision(store: &Store, ctx: &Ctx, records: &Records, args: Args) -> R {
    let Some(wanted) = args.pos.first() else {
        return Err(Exc::type_error("precision_get() takes a name"));
    };
    for id in store.ids("decimal.precision") {
        let one = Value::records("decimal.precision", vec![id], Rc::clone(&records.env));
        if ops::getitem(ctx, &one, &Value::str("name"))?.py_eq(wanted) {
            return ops::getitem(ctx, &one, &Value::str("digits"));
        }
    }
    Err(Exc::not_lowered(format!(
        "the decimal precision {wanted:?} is not loaded"
    )))
}

/// `account.move.line.create`.
fn create_lines(store: &Store, ctx: &Ctx, lines: &Records, args: Args) -> R {
    let none = Value::records(LINE, Vec::new(), Rc::clone(&lines.env));
    let all = match args.pos.first() {
        Some(Value::List(all)) => all.borrow().clone(),
        Some(one) => vec![one.clone()],
        None => return Err(Exc::type_error("create() takes values")),
    };
    let all: Vec<Value> = all
        .iter()
        .map(|v| sanitized(ctx, lines, v))
        .collect::<R<_>>()?;
    let records = store.orm(
        ctx,
        lines,
        "create",
        Args::new().pos(Value::list(all.clone())),
    )?;
    let created: Vec<(Value, Value)> = iter(&records)?.collect()?.into_iter().zip(all).collect();
    let held = container(&none)?;
    let (inner, inner_records, inner_ctx) = (held.clone(), records.clone(), ctx.clone());
    // The lines exist before the context manager looks for the ones before
    // them, but it only looks into the container, which is empty until then.
    let sync = || {
        let (inner_ctx, inner, inner_records) =
            (inner_ctx.clone(), inner.clone(), inner_records.clone());
        sync_line_amounts(ctx, &none, &held, move || {
            ops::setitem(
                &inner_ctx,
                &inner,
                Value::str("records"),
                inner_records.clone(),
            )
        })
    };
    protect_each(store, &created, &sync)?;
    Ok(records)
}

/// Protect what each new line was given while `body` runs.
fn protect_each(store: &Store, created: &[(Value, Value)], body: &dyn Fn() -> R<()>) -> R<()> {
    let Some(((made, values), rest)) = created.split_first() else {
        return body();
    };
    let Value::Records(made) = made else {
        return Err(Exc::type_error("create() made no record"));
    };
    store.protecting(LINE, &made.ids, &names(values)?, || {
        protect_each(store, rest, body)
    })
}

/// `account.move.line.write`.
fn write_lines(store: &Store, ctx: &Ctx, lines: &Records, args: Args) -> R {
    let Some(values) = args.pos.first() else {
        return Err(Exc::type_error("write() takes values"));
    };
    let has = |name: &str| values.with_dict(|d| d.get(&Value::str(name)).cloned());
    if let Some(account) = has("account_id").filter(Value::truthy) {
        let account = match account {
            Value::Int(id) => Value::records("account.account", vec![id], Rc::clone(&lines.env)),
            account => account,
        };
        if !ops::getitem(ctx, &account, &Value::str("active"))?.truthy() {
            return Err(refused("UserError", "You cannot use an archived account."));
        }
    }
    let recheck = has("account_id").is_some() || has("currency_id").is_some();
    let given = names(values)?;
    let records = Value::records(LINE, lines.ids.to_vec(), Rc::clone(&lines.env));
    // A line that would keep its values is left alone. An amount keeps its
    // value while the difference is below the rounding of its currency.
    let mut changing = Vec::new();
    for id in lines.ids.iter() {
        let line = Value::records(LINE, vec![*id], Rc::clone(&lines.env));
        for name in &given {
            let args = Args::new()
                .pos(line.clone())
                .pos(values.clone())
                .pos(Value::Str(Rc::clone(name)));
            let moves = Value::records(MOVE, Vec::new(), Rc::clone(&lines.env));
            if ops::call_method(ctx, &moves, "_field_will_change", args)?.truthy() {
                changing.push(*id);
                break;
            }
        }
    }
    store.forget_new(LINE);
    reconcile::break_changed(store, ctx, lines, values)?;
    // Percentages are compared as they are given and rounded when written.
    let values = sanitized(ctx, lines, values)?;
    let (inner_store, inner_ctx) = (store.clone(), ctx.clone());
    let inner = Records {
        ids: changing.into(),
        ..lines.clone()
    };
    store.protecting(LINE, &lines.ids, &given, || {
        sync_line_amounts(ctx, &records, &container(&records)?, move || {
            inner_store.orm(&inner_ctx, &inner, "write", Args::new().pos(values.clone()))?;
            if recheck && !inner.ids.is_empty() {
                check_accounts(&inner_ctx, &Value::Records(Rc::new(inner.clone())))?;
            }
            Ok(())
        })
    })?;
    Ok(Value::Bool(true))
}

fn refused(kind: &str, message: &str) -> Exc {
    Exc::new(&format!("odoo.exceptions.{kind}"), message)
}

/// What Odoo checks of the accounts of journal items once all is written.
fn check_accounts(ctx: &Ctx, lines: &Value) -> R<()> {
    let check = "_check_constrains_account_id_journal_id";
    ops::call_method(ctx, lines, check, Args::new()).map(|_| ())
}

impl Invoices {
    /// Invoices of `company`, seen on `today`, computed as Python 3.`python_minor`
    /// would. Load the records they refer to into `store`.
    pub fn new(company: i64, today: Option<Date>, python_minor: u8) -> Result<Self, String> {
        Self::with(company, 1, today, python_minor, None)
    }

    /// The same when only the one2many fields `complete` names are loaded.
    fn with(
        company: i64,
        user: i64,
        today: Option<Date>,
        python_minor: u8,
        complete: Option<BTreeSet<(String, String)>>,
    ) -> Result<Self, String> {
        let store = Store::new(Setup {
            registry: Registry::parse(FIELDS, MODELS, CHECKS)?,
            company,
            user,
            today,
            float_round: Some(od_generated::odoo_tools_float_utils__float_round),
            answers: [
                ("_get_rates", rates as od_orm::Answer),
                // Only decides whether a rate is read with other rights.
                ("_get_company_ids", no_ids),
                ("_get_filtered_supplier", suppliers),
                ("_sequence_matches_date", name_fits),
                ("_update_sequence_made_gap", gap_later),
                ("_get_last_sequence", last_number),
                ("_get_invoice_computed_reference", computed_reference),
                ("account.lock_exception.search", lock_exception),
                ("_deduce_sequence_number_reset", number_reset),
                ("account.move._compute_split_sequence", split_name),
                ("account.move._constrains_date_sequence", dated_as_numbered),
                ("_format_lock_dates", lock_dates),
                ("account.move.line._constrains_matching_number", unmatched),
                ("_get_distribution", distribution),
                ("_get_all_plans", plans),
                ("_accessible_branches", itself),
                ("_is_internal", internal),
                // `pg` refuses the company that has some.
                ("account.move._compute_narration", none),
                ("precision_get", precision),
                // Analytic lines are made of posted items.
                ("_inverse_analytic_distribution", none),
                ("account.move.line.create", create_lines),
                ("account.move.line.write", write_lines),
                ("account.move.line.__set__", write_lines),
                ("account.move.line.unlink", reconcile::delete_lines),
                ("_reconciled_by_number", reconcile::by_number),
                (
                    "account.partial.reconcile.create",
                    reconcile::create_partials,
                ),
                ("account.full.reconcile.create", reconcile::create_fulls),
                ("account.move.create", reconcile::entries),
                ("account.move._post", reconcile::post_later),
                ("account.move.search", reconcile::cash_basis_entries),
                ("account.move.write", reconcile::write_moves),
                ("account.move.unlink", reconcile::no_deletion),
                ("account.move.line.reconcile", reconcile::all_together),
                ("_reconcile_plan", reconcile::plan),
                // Who reconciles may read what is reconciled.
                ("_filtered_access", itself),
                ("_create_tax_cash_basis_moves", reconcile::no_cash_basis),
                ("_set_draft_caba_move_vals", reconcile::no_cash_basis_values),
                // Empty in `account`; `sale` and `point_of_sale` have one.
                ("_invoice_paid_hook", none),
            ]
            .into(),
            queries: vec![
                ("counterpart_move.move_type", reconcile::counterparts),
                ("FROM account_partial_reconcile part", reconcile::amounts),
                ("SET matching_number = CASE", reconcile::number_lines),
                ("WITH previous AS", term_accounts),
            ],
            complete,
        });
        let ctx = Ctx::new(store.host(), od_generated::METHODS, python_minor);
        Ok(Self::inside(&store, &ctx))
    }

    /// The same invoices, for a method that is called while they change.
    fn inside(store: &Store, ctx: &Ctx) -> Self {
        Self {
            store: store.clone(),
            ctx: ctx.clone(),
            failed: Cell::new(false),
        }
    }

    fn records(&self, model: &str, ids: Vec<i64>) -> Value {
        Value::records(model, ids, Rc::new(Env::default()))
    }

    /// A field of a move or a journal item.
    pub fn field(&self, model: &str, id: i64, name: &str) -> R {
        ops::getitem(&self.ctx, &self.records(model, vec![id]), &Value::str(name))
    }

    /// The journal items of a move.
    pub fn lines(&self, id: i64) -> R<Vec<i64>> {
        match self.field(MOVE, id, "line_ids")? {
            Value::Records(r) => Ok(r.ids.to_vec()),
            other => Err(Exc::type_error(format!(
                "line_ids is a '{}'",
                other.type_name()
            ))),
        }
    }

    /// The totals and the payment state of a move once it is posted: what is
    /// open is then what its payment term lines say, not its tax totals.
    fn total_as_posted(&self, id: i64) -> R<()> {
        self.change(|| {
            self.store.load(MOVE, id, "state", Value::str("posted"));
            self.store.add_to_compute(MOVE, id, "payment_state");
            let fields = self.store.registry().fields(MOVE);
            for (name, _) in fields.filter(|(_, f)| f.compute == "_compute_amount") {
                self.store.add_to_compute(MOVE, id, name);
            }
            self.store.settle(&self.ctx, LINE)
        })
    }

    /// `lines.reconcile()`.
    pub fn reconcile(&self, lines: &[i64]) -> R<()> {
        self.change(|| {
            let lines = self.records(LINE, lines.to_vec());
            self.reconcile_plan(&lines, Value::list(vec![lines.clone()]))
        })
    }

    /// `lines.remove_move_reconcile()`.
    pub fn unreconcile(&self, lines: &[i64]) -> R<()> {
        self.change(|| {
            let lines = self.records(LINE, lines.to_vec());
            ops::call_method(&self.ctx, &lines, "remove_move_reconcile", Args::new())?;
            self.store.settle(&self.ctx, LINE)
        })
    }

    /// Reconcile posted moves with those that were just posted to reverse them,
    /// in this order.
    fn reconcile_reversed(&self, reverses: &[i64], cancels: bool) -> R<()> {
        self.change(|| {
            let reverses = self.records(MOVE, reverses.to_vec());
            let of = ops::getitem(&self.ctx, &reverses, &Value::str("reversed_entry_id"))?;
            let args = Args::new().pos(reverses).pos(Value::Bool(cancels));
            ops::call_method(&self.ctx, &of, "_reconcile_reversed_moves", args)?;
            self.store.settle(&self.ctx, LINE)
        })
    }

    /// Write journal items of a move through the move.
    fn write_items(&self, env: &Rc<Env>, id: i64, changes: Vec<(i64, Value)>) -> R<()> {
        let (ctx, record) = (self.ctx.clone(), self.records(MOVE, vec![id]));
        let by_hand = Value::str("is_manually_modified");
        let (own, env) = (record.clone(), Rc::clone(env));
        let quiet = skips_sync(&env);
        let body = move || -> R<()> {
            for (line, values) in &changes {
                let line = Value::records(LINE, vec![*line], Rc::clone(&env));
                ops::call_method(&ctx, &line, "write", Args::new().pos(values.clone()))?;
            }
            ops::setitem(&ctx, &own, by_hand.clone(), Value::Bool(true))
        };
        if quiet {
            body()?;
        } else {
            self.sync(&record, &container(&record)?, Rc::new(body))?;
        }
        self.balanced(id)
    }

    /// `lines._reconcile_plan(plan)`.
    fn reconcile_plan(&self, lines: &Value, plan: Value) -> R<()> {
        let ctx = &self.ctx;
        let plan = Args::new().pos(plan);
        let plan = ops::call_method(ctx, lines, "_optimize_reconciliation_plan", plan)?;
        let mut pair = ops::unpack(&plan, 2)?;
        let (Some(plan), Some(all)) = (pair.next(), pair.next()) else {
            return Err(Exc::type_error("a plan and its lines"));
        };
        let moves = ops::getitem(ctx, &all, &Value::str("move_id"))?;
        // Taking up the terms of an invoice again is a `write`, and any
        // `write` on a move marks it so.
        for one in iter(&moves)?.collect()? {
            let invoice = Args::new().pos(Value::Bool(true));
            if ops::call_method(ctx, &one, "is_invoice", invoice)?.truthy()
                && ops::getitem(ctx, &one, &Value::str("needed_terms_dirty"))?.truthy()
            {
                let name = Value::str("is_manually_modified");
                ops::setitem(ctx, &one, name, Value::Bool(true))?;
            }
        }
        let body = {
            let (ctx, lines) = (ctx.clone(), lines.clone());
            move || -> R<()> {
                let args = Args::new().pos(plan.clone()).pos(all.clone());
                ops::call_method(&ctx, &lines, "_reconcile_plan_with_sync", args).map(|_| ())
            }
        };
        self.sync(&moves, &container(&moves)?, Rc::new(body))?;
        if let Value::Records(moves) = &moves {
            for id in moves.ids.iter() {
                self.balanced(*id)?;
            }
        }
        self.store.settle(ctx, LINE)
    }

    /// The values of the analytic lines of a journal item.
    fn analytic_lines(&self, line: i64) -> R<Vec<Value>> {
        let line = self.records(LINE, vec![line]);
        iter(&ops::call_method(
            &self.ctx,
            &line,
            "_prepare_analytic_lines",
            Args::new(),
        )?)?
        .collect()
    }

    /// `account.move.create`: a draft with these values and lines. `values`
    /// are the move's as they are once its defaults are filled in; `given` are
    /// the names of those the user gave.
    pub fn create(&self, values: &Value, given: &[Rc<str>], lines: Vec<Value>) -> R<i64> {
        self.change(|| self.create_draft(&Rc::default(), values, given, lines))
    }

    /// Make a change, unless an earlier one failed half way.
    fn change<T>(&self, body: impl FnOnce() -> R<T>) -> R<T> {
        if self.failed.get() {
            return Err(Exc::not_lowered("a change after one that failed"));
        }
        let done = body();
        self.failed.set(done.is_err());
        done
    }

    fn create_draft(
        &self,
        env: &Rc<Env>,
        values: &Value,
        given: &[Rc<str>],
        lines: Vec<Value>,
    ) -> R<i64> {
        let moves = container(&self.records(MOVE, Vec::new()))?;
        let id = self.store.begin(MOVE);
        let record = self.records(MOVE, vec![id]);
        let (ctx, store, held) = (self.ctx.clone(), self.store.clone(), moves.clone());
        let values = values.clone();
        let changes = lines.into_iter().map(Change::Create).collect::<Vec<_>>();
        let record_ = record.clone();
        let (env, quiet) = (Rc::clone(env), skips_sync(env));
        let body = move || -> R<()> {
            for name in names(&values)? {
                let value = ops::getitem(&ctx, &values, &Value::Str(Rc::clone(&name)))?;
                store.load(
                    MOVE,
                    id,
                    &name,
                    store.convert(&ctx, &record_, &name, &value)?,
                );
            }
            apply(&ctx, &env, id, &changes)?;
            let own: Vec<Rc<str>> = names(&values)?
                .into_iter()
                .chain(["line_ids".into(), "invoice_line_ids".into()])
                .collect();
            store.validate_new(&ctx, MOVE, id, &own)?;
            ops::setitem(&ctx, &held, Value::str("records"), record_.clone())
        };
        self.store.protecting(MOVE, &[id], given, || {
            if quiet {
                return body();
            }
            self.sync(&self.records(MOVE, Vec::new()), &moves, Rc::new(body))
        })?;
        self.balanced(id)?;
        self.store
            .load(MOVE, id, "is_manually_modified", Value::Bool(false));
        self.store.settle(&self.ctx, LINE)?;
        Ok(id)
    }

    /// `account.move.write`.
    pub fn write(&self, id: i64, values: &Value, changes: Vec<Change>) -> R<()> {
        self.change(|| self.write_draft(id, values, changes))
    }

    /// Date an invoice that is posted without a date of its own. A currency
    /// rate that is not the one of the day it was `created` is a user's, and
    /// stays.
    pub fn date_invoice(&self, id: i64, date: Date, created: Date) -> R<()> {
        let ctx = &self.ctx;
        let record = self.records(MOVE, vec![id]);
        let expected = ops::call_method(
            ctx,
            &record,
            "_get_expected_currency_rate_at",
            Args::new().pos(Value::Date(created)),
        )?;
        let rates = Args::new()
            .pos(self.field(MOVE, id, "invoice_currency_rate")?)
            .pos(expected)
            .kw("precision_digits", Value::Int(9));
        let by_hand = od_generated::odoo_tools_float_utils__float_compare(ctx, rates)?.truthy();
        let kept: Vec<Rc<str>> = by_hand
            .then(|| "invoice_currency_rate".into())
            .into_iter()
            .collect();
        let mut values = Dict::default();
        values.insert(Value::str("invoice_date"), Value::Date(date))?;
        let values = Value::dict(values);
        self.store
            .protecting(MOVE, &[id], &kept, || self.write(id, &values, Vec::new()))
    }

    fn write_draft(&self, id: i64, values: &Value, changes: Vec<Change>) -> R<()> {
        let record = self.records(MOVE, vec![id]);
        let (ctx, store, given) = (self.ctx.clone(), self.store.clone(), names(values)?);
        let recheck = given
            .iter()
            .any(|n| matches!(&**n, "journal_id" | "currency_id"));
        self.may_write(id, values, !changes.is_empty())?;
        // A journal numbers its own moves: one that was never posted starts anew.
        let renamed = given.iter().any(|n| &**n == "journal_id")
            && self.field(MOVE, id, "name")?.truthy()
            && !self.field(MOVE, id, "posted_before")?.truthy();
        if given.iter().any(|n| &**n == "journal_id") {
            store.note(LEAVING, id, Value::Bool(renamed));
        }
        if given.iter().any(|n| &**n == "is_manually_modified") {
            store.note(BY_HAND, id, Value::Bool(true));
        }
        let posted = Value::str("posted");
        let stays_posted = |s: &Value| s.py_eq(&posted);
        let was = if stays_posted(&self.field(MOVE, id, "state")?) {
            self.closed(id)?
        } else {
            BTreeMap::new()
        };
        let (values, record_) = (values.clone(), record.clone());
        let body = move || -> R<()> {
            let Value::Records(r) = &record_ else {
                return Err(Exc::type_error("a move is a record"));
            };
            let mut names = store.set(&ctx, MOVE, id, &values, &r.env)?;
            if !changes.is_empty() {
                apply(&ctx, &Rc::default(), id, &changes)?;
                store.changed(MOVE, id, "invoice_line_ids");
                names.push("invoice_line_ids".into());
            }
            let names: Vec<&str> = names.iter().map(|n| &**n).collect();
            store.validate(&ctx, MOVE, id, &names)?;
            if renamed {
                ops::setitem(&ctx, &record_, Value::str("name"), Value::Bool(false))?;
                ops::call_method(&ctx, &record_, "_compute_name", Args::new())?;
            }
            Ok(())
        };
        self.store.protecting(MOVE, &[id], &given, || {
            self.sync(&record, &container(&record)?, Rc::new(body))
        })?;
        if stays_posted(&self.field(MOVE, id, "state")?) {
            self.may_change(id, &was)?;
        }
        self.balanced(id)?;
        if recheck {
            check_accounts(&self.ctx, &self.field(MOVE, id, "line_ids")?)?;
        }
        self.store.settle(&self.ctx, LINE)
    }

    /// What a closed period fixes of the lines of a move.
    fn closed(&self, id: i64) -> R<BTreeMap<i64, Vec<Value>>> {
        let of = |line: i64| {
            CLOSED
                .iter()
                .map(move |(name, _)| self.field(LINE, line, name))
        };
        self.lines(id)?
            .into_iter()
            .map(|line| Ok((line, of(line).collect::<R<_>>()?)))
            .collect()
    }

    /// Refuse what changed of the lines of a posted move in a closed period.
    fn may_change(&self, id: i64, was: &BTreeMap<i64, Vec<Value>>) -> R<()> {
        let (mut any, mut taxed) = (false, Vec::new());
        for (line, now) in self.closed(id)? {
            let Some(was) = was.get(&line) else { continue };
            let mut changed = CLOSED
                .iter()
                .zip(was.iter().zip(&now))
                .filter(|(_, (a, b))| !a.py_eq(b))
                .peekable();
            any |= changed.peek().is_some();
            if changed.any(|((_, taxed), _)| *taxed) {
                taxed.push(line);
            }
        }
        if any {
            let record = self.records(MOVE, vec![id]);
            ops::call_method(&self.ctx, &record, "_check_fiscal_lock_dates", Args::new())?;
        }
        if !taxed.is_empty() {
            let lines = self.records(LINE, taxed);
            ops::call_method(&self.ctx, &lines, "_check_tax_lock_date", Args::new())?;
        }
        Ok(())
    }

    /// What `account.move.write` refuses before it changes anything.
    fn may_write(&self, id: i64, values: &Value, lines: bool) -> R<()> {
        let ctx = &self.ctx;
        let new = |name: &str| values.with_dict(|d| d.get(&Value::str(name)).cloned());
        let old = |name: &str| self.field(MOVE, id, name);
        if let Some(journal) = new("journal_id") {
            let same = match (&journal, &old("journal_id")?) {
                (Value::Int(new), Value::Records(old)) => *old.ids == [*new],
                (new, old) => new.py_eq(old),
            };
            let name = old("name")?;
            if !same && name.truthy() && !name.py_eq(&Value::str("/")) {
                let way_out = "unless the name is removed or set to \"/\". This might create a gap in the sequence.";
                if old("posted_before")?.truthy() {
                    let what = "You cannot edit the journal of an account move if it has been posted once,";
                    return Err(refused("UserError", &format!("{what} {way_out}")));
                }
                if !matches!(old("sequence_number")?, Value::Int(0 | 1)) {
                    let what = "You cannot edit the journal of an account move with a sequence number assigned,";
                    return Err(refused("UserError", &format!("{what} {way_out}")));
                }
            }
        }
        let posted = Value::str("posted");
        if !old("state")?.py_eq(&posted) {
            return Ok(());
        }
        let leaves = new("state").is_some_and(|s| !s.py_eq(&posted));
        let moved = new("date").is_some_and(|new| old("date").is_ok_and(|old| !new.py_eq(&old)));
        if leaves || moved {
            let record = self.records(MOVE, vec![id]);
            ops::call_method(ctx, &record, "_check_fiscal_lock_dates", Args::new())?;
            ops::call_method(ctx, &old("line_ids")?, "_check_tax_lock_date", Args::new())?;
        }
        let mut fixed: Vec<Rc<str>> = names(values)?;
        fixed.extend(lines.then(|| "invoice_line_ids".into()));
        fixed.retain(|name| NOT_ONCE_POSTED.contains(&&**name));
        if leaves || fixed.is_empty() {
            return Ok(());
        }
        let known = [old("name")?, old("ref")?].into_iter().find(Value::truthy);
        let known = match known {
            Some(Value::Str(name)) => name.to_string(),
            _ => id.to_string(),
        };
        let what = "You cannot modify the following readonly fields on the posted move";
        Err(refused(
            "UserError",
            &format!("{what} {known}: {}", fixed.join(", ")),
        ))
    }

    /// `account.move._check_balanced`, once everything is in its place.
    fn balanced(&self, id: i64) -> R<()> {
        let mut sum = 0.0;
        for line in self.lines(id)? {
            match self.field(LINE, line, "balance")? {
                Value::Float(balance) => sum += balance,
                other => {
                    let kind = other.type_name();
                    return Err(Exc::type_error(format!("a balance that is a '{kind}'")));
                }
            }
        }
        let currency = self.field(MOVE, id, "company_currency_id")?;
        let sum = Args::new().pos(Value::Float(sum));
        if ops::call_method(&self.ctx, &currency, "is_zero", sum)?.truthy() {
            return Ok(());
        }
        Err(refused("UserError", "The entry is not balanced."))
    }

    /// `with moves._sync_dynamic_lines(container): body`. Each entry of the
    /// stack wraps the next, so after the body the last one acts first.
    fn sync(&self, moves: &Value, container: &Value, body: Rc<dyn Fn() -> R<()>>) -> R<()> {
        let ctx = &self.ctx;
        let empty = || self::container(&self.records(MOVE, Vec::new()));
        let (tax, invoice, misc) = (empty()?, empty()?, empty()?);
        let split = {
            let (ctx, container) = (ctx.clone(), container.clone());
            let (tax, invoice, misc) = (tax.clone(), invoice.clone(), misc.clone());
            move || -> R<()> {
                let key = Value::str("records");
                let all = ops::getitem(&ctx, &container, &key)?;
                let mut sides = [Vec::new(), Vec::new(), Vec::new()];
                for one in iter(&all)?.collect()? {
                    let is = |name| {
                        ops::call_method(&ctx, &one, name, Args::new().pos(Value::Bool(true)))
                    };
                    let is_invoice = is("is_invoice")?.truthy();
                    let read = |name: &str| ops::getitem(&ctx, &one, &Value::str(name));
                    let lines = read("line_ids")?;
                    let has = |name: &str| {
                        ops::getitem(&ctx, &lines, &Value::str(name)).map(|v| v.truthy())
                    };
                    let id = ops::attr(&ctx, &one, "id")?;
                    if is_invoice || has("tax_ids")? || has("tax_repartition_line_id")? {
                        sides[0].push(id.clone());
                    }
                    if is_invoice {
                        sides[1].push(id.clone());
                    }
                    if ops::call_method(&ctx, &one, "is_entry", Args::new())?.truthy()
                        && !read("tax_cash_basis_origin_move_id")?.truthy()
                    {
                        sides[2].push(id);
                    }
                }
                for (side, ids) in [&tax, &invoice, &misc].into_iter().zip(sides) {
                    let records =
                        ops::call_method(&ctx, &all, "browse", Args::new().pos(Value::list(ids)))?;
                    ops::setitem(&ctx, side, key.clone(), records)?;
                }
                Ok(())
            }
        };
        split()?;
        let dynamic = |key: &str, needed: &str, dirty: &str, kind: &str| {
            let text = |name: &str, value: &str| (name.to_owned(), Value::str(value));
            let words = [
                text("existing_key_fname", key),
                text("needed_vals_fname", needed),
                text("needed_dirty_fname", dirty),
                text("line_type", kind),
                ("container".to_owned(), invoice.clone()),
            ];
            (
                "_sync_dynamic_line",
                words
                    .into_iter()
                    .fold(Args::new(), |args, (name, value)| args.kw(&name, value)),
            )
        };
        let on = |name, side: &Value| (name, Args::new().pos(side.clone()));
        let stack = [
            dynamic(
                "term_key",
                "needed_terms",
                "needed_terms_dirty",
                "payment_term",
            ),
            on("_sync_unbalanced_lines", &misc),
            on("_sync_rounding_lines", &invoice),
            dynamic(
                "discount_allocation_key",
                "line_ids.discount_allocation_needed",
                "line_ids.discount_allocation_dirty",
                "discount",
            ),
            on("_sync_tax_lines", &tax),
            on("_sync_non_deductible_base_lines", &invoice),
            dynamic(
                "epd_key",
                "line_ids.epd_needed",
                "line_ids.epd_dirty",
                "epd",
            ),
            on("_sync_invoice", &invoice),
        ];
        // The innermost: the amounts of the lines there were, then the body.
        let lines = ops::getitem(ctx, moves, &Value::str("line_ids"))?;
        let mut run: Rc<dyn Fn() -> R<()>> = {
            let (ctx, moves) = (ctx.clone(), moves.clone());
            Rc::new(move || {
                let held = self::container(&lines)?;
                let (body, moves, inner_ctx, inner) =
                    (Rc::clone(&body), moves.clone(), ctx.clone(), held.clone());
                sync_line_amounts(&ctx, &lines, &held, move || {
                    body()?;
                    let now = ops::getitem(&inner_ctx, &moves, &Value::str("line_ids"))?;
                    ops::setitem(&inner_ctx, &inner, Value::str("records"), now)
                })?;
                split()
            })
        };
        for (name, args) in stack.into_iter().rev() {
            let (ctx, moves, inner) = (ctx.clone(), moves.clone(), run);
            run = Rc::new(move || {
                let inner = Rc::clone(&inner);
                let body = func("with", move |_, _| inner().map(|()| Value::None));
                ops::call_method(&ctx, &moves, name, args.clone().kw("yield", body)).map(|_| ())
            });
        }
        run()
    }
}

/// Whether nothing brings the lines of a move up to date after a change.
fn skips_sync(env: &Env) -> bool {
    let skips = env.context.get(&Value::str("skip_invoice_sync"));
    skips.is_some_and(Value::truthy)
}

/// `_prevent_automatic_line_deletion`: a user does not delete what Odoo adds.
fn keep_automatic(ctx: &Ctx, line: &Value) -> R<()> {
    let read = |of: &Value, name: &str| ops::getitem(ctx, of, &Value::str(name));
    let kind = read(line, "display_type")?;
    let message = if kind.py_eq(&Value::str("payment_term")) {
        "You cannot delete a payable/receivable line as it would not be consistent with the payment terms"
    } else if kind.py_eq(&Value::str("tax"))
        && read(&read(&read(line, "move_id")?, "line_ids")?, "tax_ids")?.truthy()
    {
        "You cannot delete a tax line as it would impact the tax report"
    } else {
        return Ok(());
    };
    Err(refused("ValidationError", message))
}

/// The commands on `invoice_line_ids`.
fn apply(ctx: &Ctx, env: &Rc<Env>, id: i64, changes: &[Change]) -> R<()> {
    let lines = |ids| Value::records(LINE, ids, Rc::clone(env));
    // The lines of another move would be changed without what follows from it.
    let own = |line: i64| -> R<Value> {
        let line_ = lines(vec![line]);
        match ops::getitem(ctx, &line_, &Value::str("move_id"))? {
            Value::Records(r) if *r.ids == [id] => Ok(line_),
            _ => Err(Exc::not_lowered(format!("line {line} is not of move {id}"))),
        }
    };
    let mut new = Vec::new();
    let create = |new: &mut Vec<Value>| -> R<()> {
        if !new.is_empty() {
            let all = Args::new().pos(Value::list(std::mem::take(new)));
            ops::call_method(ctx, &lines(Vec::new()), "create", all)?;
        }
        Ok(())
    };
    for change in changes {
        if !matches!(change, Change::Create(_)) {
            create(&mut new)?;
        }
        match change {
            Change::Create(values) => {
                let mut line = Dict::default();
                ops::update(&mut line, values)?;
                line.insert(Value::str("move_id"), Value::Int(id))?;
                new.push(Value::dict(line));
            }
            Change::Update(line, values) => {
                ops::call_method(ctx, &own(*line)?, "write", Args::new().pos(values.clone()))?;
            }
            Change::Delete(line) => {
                let line = own(*line)?;
                keep_automatic(ctx, &line)?;
                ops::call_method(ctx, &line, "unlink", Args::new())?;
            }
        }
    }
    create(&mut new)
}
