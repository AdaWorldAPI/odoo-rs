//! What Odoo's compiled methods ask of the world besides records: settings,
//! rights, texts for people, and the queries that `odoo.toml` leaves out.

use std::collections::BTreeMap;
use std::rc::Rc;

use od_orm::{Answer, Function, Store};
use ruff_python_polyfill::{iter, ops, Args, Ctx, Exc, Records, Value, R};

/// The note, by partner, of how often its rank rises.
pub(crate) const RANKS: [&str; 2] = ["customer_rank", "supplier_rank"];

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
    // What is asked of each group: its records, or all that a field has in
    // them, where a record that a field leads to is its number.
    let mut asked = Vec::new();
    for one in iter(what)?.collect()? {
        let known = match &one {
            Value::Str(spec) if &**spec == "id:recordset" => Some(None),
            Value::Str(spec) => spec
                .strip_suffix(":array_agg")
                .map(|field| Some(field.to_owned())),
            _ => None,
        };
        asked.push(known.ok_or_else(|| Exc::not_lowered(format!("_read_group() of {what:?}")))?);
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
    let mut rows = Vec::new();
    for (mut key, ids) in groups {
        for field in &asked {
            let Some(field) = field else {
                key.push(Value::records(
                    &records.model,
                    ids.clone(),
                    Rc::clone(&records.env),
                ));
                continue;
            };
            let mut all = Vec::new();
            for id in &ids {
                let one = Value::records(&records.model, vec![*id], Rc::clone(&records.env));
                all.push(match ops::getitem(ctx, &one, &Value::str(&**field))? {
                    Value::Records(to) => to.ids.first().map_or(Value::None, |id| Value::Int(*id)),
                    Value::Bool(false) => Value::None,
                    value => value,
                });
            }
            key.push(Value::list(all));
        }
        rows.push(Value::tuple(key));
    }
    Ok(Value::list(rows))
}

/// The answers, by method.
pub(crate) fn answers() -> BTreeMap<&'static str, Answer> {
    [
        ("_read_group", grouped as Answer),
        ("_increase_rank", raise_rank),
        ("_detach_attachments", no_files),
        ("_get_asset_links", crate::qweb::asset_links),
        ("_get_error_info", crate::qweb::failed),
        ("_generate_code", crate::qweb::forbidden),
        // Not installed, as far as this goes: what Odoo says then is its own.
        ("get_wkhtmltopdf_state", |_, _, _, _| {
            Ok(Value::str("install"))
        }),
        ("_synchronize_from_moves", of_nothing),
        ("action_undo_reconciliation", of_nothing),
        ("clear_cache", |_, ctx, _, _| {
            ctx.forget();
            Ok(Value::None)
        }),
    ]
    .into()
}

/// The server that a request goes to, for what is said of it.
fn server_of(args: &Args) -> String {
    let Some(Value::Str(url)) = args.pos.first() else {
        return "another server".to_owned();
    };
    let host = url.split_once("://").map_or(&**url, |(_, rest)| rest);
    host.split(['/', '?']).next().unwrap_or(host).to_owned()
}

/// `requests.get(url)`, which nothing here sends.
fn no_request(_: &Store, _: &Ctx, args: Args) -> R {
    Err(Exc::not_lowered(format!(
        "a request to {}",
        server_of(&args)
    )))
}

/// `requests.get(url)` where there is no network.
fn unreachable(_: &Store, _: &Ctx, args: Args) -> R {
    let why = format!("no network to reach {}", server_of(&args));
    Err(Exc::new("requests.exceptions.RequestException", why))
}

/// `babel_locale_parse(lang_code)`: the locale is its code here, and
/// `harvest/locales.tsv` has what babel knows of it.
fn locale_of(_: &Store, _: &Ctx, args: Args) -> R {
    match args.pos.first() {
        Some(Value::Str(code)) if crate::locale::has(code) => Ok(Value::Str(Rc::clone(code))),
        // Odoo then takes the locale of its server.
        other => Err(Exc::not_lowered(format!("the locale of {other:?}"))),
    }
}

fn named<'a>(args: &'a Args, at: usize, name: &str) -> Option<&'a Value> {
    let named = args.kw.iter().find(|(known, _)| &**known == name);
    named.map(|(_, value)| value).or_else(|| args.pos.get(at))
}

/// `babel.dates.format_date(date, format=pattern, locale=locale)`.
fn format_date(_: &Store, _: &Ctx, args: Args) -> R {
    let given = (
        args.pos.first(),
        named(&args, 1, "format"),
        named(&args, 2, "locale"),
    );
    match given {
        (Some(Value::Date(date)), Some(Value::Str(pattern)), Some(Value::Str(locale))) => {
            Ok(Value::str(crate::locale::date(*date, pattern, locale)?))
        }
        other => Err(Exc::not_lowered(format!(
            "babel's format_date() of {other:?}"
        ))),
    }
}

/// `format_list(env, items, style, lang_code)`, as Odoo's: in the language of
/// the environment, and in the standard style where the language has not the
/// one that is asked for.
fn format_list(_: &Store, ctx: &Ctx, args: Args) -> R {
    let (Some(env), Some(all)) = (args.pos.first(), args.pos.get(1)) else {
        return Err(Exc::type_error(
            "format_list() takes an environment and items",
        ));
    };
    let all: Vec<String> = iter(all)?
        .collect()?
        .iter()
        .map(ruff_python_polyfill::format::str)
        .collect();
    let language = match named(&args, 3, "lang_code").filter(|code| code.truthy()) {
        Some(code) => code.clone(),
        None => {
            let lang = od_generated::odoo_tools_misc__get_lang(ctx, Args::new().pos(env.clone()))?;
            ops::attr(ctx, &lang, "code")?
        }
    };
    let Value::Str(language) = &language else {
        return Err(Exc::type_error("a language has a code"));
    };
    if !crate::locale::has(language) {
        return Err(Exc::not_lowered(format!("a list in {language}")));
    }
    let style = match named(&args, 2, "style") {
        Some(Value::Str(style)) if crate::locale::has_lists(language, style) => &**style,
        _ => "standard",
    };
    Ok(Value::str(crate::locale::list(&all, style, language)?))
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

/// `uuid.uuid4()`, as a text. The database draws it, so that a run that is
/// recorded has it in what it asked.
fn uuid(store: &Store, _: &Ctx, _: Args) -> R {
    let rows = store.ask("SELECT gen_random_uuid()::text", &Value::list(Vec::new()))?;
    let drawn = rows.into_iter().flatten().next();
    drawn.ok_or_else(|| Exc::not_lowered("a random number"))
}

/// `werkzeug.datastructures.iter_multi_items(mapping)`: each key with its value,
/// with each of them where there is a list, and pairs as they are.
fn multi_items(_: &Store, _: &Ctx, args: Args) -> R {
    let Some(mapping) = args.pos.first() else {
        return Err(Exc::type_error("iter_multi_items() takes a mapping"));
    };
    if !matches!(mapping, Value::Dict(_)) {
        return Ok(Value::list(iter(mapping)?.collect()?));
    }
    let mut out = Vec::new();
    for key in iter(mapping)?.collect()? {
        let value = mapping.with_dict(|items| items.get(&key).cloned());
        match value.unwrap_or(Value::None) {
            all @ (Value::List(_) | Value::Tuple(_)) => {
                for one in iter(&all)?.collect()? {
                    out.push(Value::tuple(vec![key.clone(), one]));
                }
            }
            one => out.push(Value::tuple(vec![key, one])),
        }
    }
    Ok(Value::list(out))
}

/// The functions of Odoo that are not compiled, by name.
pub(crate) fn functions(offline: bool) -> BTreeMap<&'static str, Function> {
    [
        (
            "requests.get",
            if offline { unreachable } else { no_request } as Function,
        ),
        ("babel.dates.format_date", format_date),
        ("odoo.tools.misc.babel_locale_parse", locale_of),
        ("odoo.tools.format_list", format_list),
        ("odoo_rs.template_key", crate::qweb::template_key),
        ("odoo_rs.template_text", crate::qweb::template_text),
        // It raises for a module among the values, which no value here is.
        ("odoo.tools.safe_eval.check_values", |_, _, args| {
            Ok(args.pos.into_iter().next().unwrap_or(Value::None))
        }),
        ("werkzeug.datastructures.iter_multi_items", multi_items),
        ("stdnum.iso7064.mod_97_10.calc_check_digits", check_digits),
        ("email.utils.getaddresses", crate::mail::addresses),
        ("html.unescape", crate::mail::unescape),
        // Where it failed, for a log that nobody keeps here.
        ("traceback.format_exc", |_, _, _| Ok(Value::str(""))),
        ("lxml.html.fragment_fromstring", crate::qweb::fragment),
        ("odoo.tools.mail.html2plaintext", crate::mail::plain_text),
        ("idna.encode", crate::mail::idna),
        (
            "odoo.tools.generate_tracking_message_id",
            crate::mail::message_id,
        ),
        ("uuid.uuid4", uuid),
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
