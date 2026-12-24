//! What Odoo's compiled methods ask of the world besides records: settings,
//! rights, texts for people, and the queries that `odoo.toml` leaves out.

use std::collections::BTreeMap;
use std::rc::Rc;

use od_orm::{Answer, Function, Store};
use ruff_python_polyfill::{iter, ops, Args, Ctx, Date, Dict, Exc, Records, Value, R};

/// The note, by partner, of how often its rank rises.
pub(crate) const RANKS: [&str; 2] = ["customer_rank", "supplier_rank"];

fn none(_: &Store, _: &Ctx, _: &Records, _: Args) -> R {
    Ok(Value::None)
}

/// A link that only the chatter shows.
fn no_link(_: &Store, _: &Ctx, _: &Records, _: Args) -> R {
    Ok(Value::str(""))
}

/// What is only done to records that no rule here changes.
fn of_nothing(_: &Store, _: &Ctx, records: &Records, _: Args) -> R {
    if records.ids.is_empty() {
        return Ok(Value::None);
    }
    Err(Exc::not_lowered(format!("a change of {}", records.model)))
}

fn given<'a>(args: &'a Args, at: usize, name: &str) -> Option<&'a Value> {
    let named = args.kw.iter().find(|(n, _)| &**n == name);
    args.pos.get(at).or(named.map(|(_, v)| v))
}

fn first(store: &Store, sql: &str, parameters: Vec<Value>) -> R<Option<Value>> {
    let rows = store.ask(sql, &Value::list(parameters))?;
    Ok(rows
        .into_iter()
        .next()
        .and_then(|row| row.into_iter().next()))
}

/// `res.currency._get_rates(company, date)`: for each currency the rate of the
/// latest day up to `date`, or else of the earliest day; a rate of the company
/// before one of no company.
fn rates(store: &Store, ctx: &Ctx, currencies: &Records, args: Args) -> R {
    let [company, day] = &*args.pos else {
        return Err(Exc::type_error("_get_rates() takes a company and a date"));
    };
    if currencies.ids.is_empty() {
        return Ok(Value::dict(Dict::default()));
    }
    let root = ops::attr(
        ctx,
        &ops::getitem(ctx, company, &Value::str("root_id"))?,
        "id",
    )?;
    let sql = "SELECT c.id, COALESCE(
          (SELECT r.rate FROM res_currency_rate r WHERE r.currency_id = c.id AND r.name <= %s
              AND (r.company_id IS NULL OR r.company_id = %s) ORDER BY r.company_id, r.name DESC LIMIT 1),
          (SELECT r.rate FROM res_currency_rate r WHERE r.currency_id = c.id
              AND (r.company_id IS NULL OR r.company_id = %s) ORDER BY r.company_id, r.name LIMIT 1), 1.0)
        FROM res_currency c WHERE c.id = ANY(%s)";
    let ids = Value::list(currencies.ids.iter().map(|id| Value::Int(*id)).collect());
    let given = Value::list(vec![day.clone(), root.clone(), root, ids]);
    let mut out = Dict::default();
    for row in store.ask(sql, &given)? {
        let mut row = row.into_iter();
        if let (Some(id), Some(rate)) = (row.next(), row.next()) {
            out.insert(id, rate)?;
        }
    }
    Ok(Value::dict(out))
}

/// The files that go with a reset invoice.
fn no_files(store: &Store, _: &Ctx, moves: &Records, _: Args) -> R {
    let ids = Value::list(moves.ids.iter().map(|id| Value::Int(*id)).collect());
    let sql = "SELECT 1 FROM ir_attachment WHERE res_model = 'account.move' AND res_id = ANY(%s)
                  AND res_field = 'invoice_pdf_report_file' LIMIT 1";
    match first(store, sql, vec![ids])? {
        None => Ok(Value::None),
        Some(_) => Err(Exc::not_lowered("an invoice with its PDF")),
    }
}

/// `res.partner._increase_rank(field, n)`, which Odoo does after its
/// transaction in another one.
fn raise_rank(store: &Store, _: &Ctx, partners: &Records, args: Args) -> R {
    let Some(Value::Str(field)) = args.pos.first() else {
        return Err(Exc::type_error("_increase_rank() takes a field"));
    };
    let Some(rank) = RANKS.into_iter().find(|rank| **rank == **field) else {
        return Err(Exc::not_lowered(format!("the rank {field}")));
    };
    let more = match given(&args, 1, "n") {
        Some(Value::Int(n)) => *n,
        _ => 1,
    };
    for id in partners.ids.iter() {
        let known = match store.noted(rank, *id) {
            Some(Value::Int(n)) => n,
            _ => 0,
        };
        store.note(rank, *id, Value::Int(known + more));
    }
    Ok(Value::None)
}

/// `_read_group(domain, groupby, ['id:recordset'])`: the records by what they
/// have in common.
fn grouped(_: &Store, ctx: &Ctx, records: &Records, args: Args) -> R {
    let (Some(domain), Some(by), Some(what)) = (
        given(&args, 0, "domain"),
        given(&args, 1, "groupby"),
        given(&args, 2, "aggregates"),
    ) else {
        return Err(Exc::not_lowered("this _read_group()"));
    };
    if !what.py_eq(&Value::list(vec![Value::str("id:recordset")])) {
        return Err(Exc::not_lowered(format!("_read_group() of {what:?}")));
    }
    let model = Value::Records(Rc::new(records.clone()));
    let order = Args::new()
        .pos(domain.clone())
        .kw("order", Value::str("id"));
    let found = ops::call_method(ctx, &model, "search", order)?;
    let by = iter(by)?.collect()?;
    let mut groups: Vec<(Vec<Value>, Vec<i64>)> = Vec::new();
    for one in iter(&found)?.collect()? {
        let key = by.iter().map(|name| ops::getitem(ctx, &one, name));
        let key = key.collect::<R<Vec<_>>>()?;
        let Value::Records(one) = &one else { continue };
        let same = |known: &[Value]| known.iter().zip(&key).all(|(a, b)| a.py_eq(b));
        match groups.iter_mut().find(|(known, _)| same(known)) {
            Some((_, ids)) => ids.extend(one.ids.iter()),
            None => groups.push((key, one.ids.to_vec())),
        }
    }
    let row = |(mut key, ids): (Vec<Value>, Vec<i64>)| {
        key.push(Value::records(&records.model, ids, Rc::clone(&records.env)));
        Value::tuple(key)
    };
    Ok(Value::list(groups.into_iter().map(row).collect()))
}

/// The answers, by method.
pub(crate) fn answers() -> BTreeMap<&'static str, Answer> {
    [
        ("_get_rates", rates as Answer),
        ("default account.move.reversal.date", |_, ctx, _, _| {
            ctx.host.today(None).map(Value::Date)
        }),
        // Rights are the caller's to check.
        ("_check_access", none),
        ("_read_group", grouped),
        ("_increase_rank", raise_rank),
        ("_detach_attachments", no_files),
        ("_synchronize_from_moves", of_nothing),
        ("action_undo_reconciliation", of_nothing),
        ("clear_cache", |_, ctx, _, _| {
            ctx.forget();
            Ok(Value::None)
        }),
        // What is said of a move is not written here.
        ("_message_log", none),
        ("_message_log_batch", none),
        ("message_post", none),
        ("_get_html_link", no_link),
    ]
    .into()
}

/// A date as an English user reads it.
fn shown(date: Date) -> String {
    let date = date.to_string();
    format!("{}/{}/{}", &date[5..7], &date[8..], &date[..4])
}

/// `format_date(env, date)`.
fn format_date(_: &Store, _: &Ctx, args: Args) -> R {
    Ok(match args.pos.get(1) {
        Some(Value::Date(date)) => Value::str(shown(*date)),
        Some(value) if !value.truthy() => Value::str(""),
        other => return Err(Exc::not_lowered(format!("format_date() of {other:?}"))),
    })
}

/// `format_list(env, items)`: `a, b, and c`.
fn format_list(_: &Store, _: &Ctx, args: Args) -> R {
    let Some(all) = args.pos.get(1) else {
        return Err(Exc::type_error("format_list() takes items"));
    };
    let all: Vec<String> = iter(all)?
        .collect()?
        .iter()
        .map(ruff_python_polyfill::format::str)
        .collect();
    Ok(Value::str(match &*all {
        [] => String::new(),
        [one] => one.clone(),
        [one, two] => format!("{one} and {two}"),
        [most @ .., last] => format!("{}, and {last}", most.join(", ")),
    }))
}

/// The language of the user, of whom only the format of a date is asked.
fn language(store: &Store, _: &Ctx, _: Args) -> R {
    let sql = "SELECT l.id FROM res_users u JOIN res_partner p ON p.id = u.partner_id
                 JOIN res_lang l ON l.code = 'en_US' AND l.code = COALESCE(p.lang, 'en_US') WHERE u.id = %s";
    match first(store, sql, vec![Value::Int(store.user())])? {
        Some(Value::Int(id)) => Ok(Value::records("res.lang", vec![id], store.env())),
        _ => Err(Exc::not_lowered("a user who does not read English")),
    }
}

/// `calc_check_digits(text)` of ISO 7064 Mod 97, 10: the digits that make the
/// number, in which a letter counts from 10 on, one more than a multiple of 97.
fn check_digits(_: &Store, _: &Ctx, args: Args) -> R {
    let Some(Value::Str(text)) = args.pos.first() else {
        return Err(Exc::type_error("calc_check_digits() takes a text"));
    };
    let mut rest = 0;
    for c in text.chars().chain("00".chars()) {
        let digit = c
            .to_digit(36)
            .ok_or_else(|| Exc::new("ValueError", "invalid literal for int() with base 36"))?;
        rest = (rest * if digit < 10 { 10 } else { 100 } + digit) % 97;
    }
    Ok(Value::str(format!("{:02}", 98 - rest)))
}

/// The functions of Odoo that are not compiled, by name.
pub(crate) fn functions() -> BTreeMap<&'static str, Function> {
    [
        ("odoo.tools.misc.format_date", format_date as Function),
        ("odoo.tools.format_list", format_list),
        ("stdnum.iso7064.mod_97_10.calc_check_digits", check_digits),
        ("odoo.tools.get_lang", language),
        ("markupsafe.Markup", |_, _, args| {
            args.pos
                .into_iter()
                .next()
                .ok_or_else(|| Exc::type_error("a text"))
        }),
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The answers are those of python-stdnum.
    #[test]
    fn check_digits_of_iso_7064() {
        let store = Store::new(od_orm::Setup::default());
        let ctx = Ctx::new(store.host(), &[], 12);
        for (text, expected) in [
            ("4354111611551114", "31"),
            ("22181321402534321446701611", "35"),
            ("123456789RF", "18"),
        ] {
            let digits = check_digits(&store, &ctx, Args::new().pos(Value::str(text)));
            assert!(digits.unwrap().py_eq(&Value::str(expected)), "{text}");
        }
    }
}
