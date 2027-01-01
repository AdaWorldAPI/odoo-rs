//! What Odoo's compiled methods ask of the world besides records: settings,
//! rights, texts for people, and the queries that `odoo.toml` leaves out.

use std::collections::BTreeMap;
use std::rc::Rc;

use od_orm::{Answer, Function, Store};
use ruff_python_polyfill::{builtins, format, iter, ops, Args, Ctx, Dict, Exc, Records, Value, R};

use crate::files;

/// The note, by partner, of how often its rank rises.
pub(crate) const RANKS: [&str; 2] = ["customer_rank", "supplier_rank"];

/// What is only done to records that no rule here changes.
fn of_nothing(_: &Store, _: &Ctx, records: &Records, _: Args) -> R {
    if records.ids.is_empty() {
        return Ok(Value::None);
    }
    Err(Exc::not_lowered(format!("a change of {}", records.model)))
}

pub(crate) fn given<'a>(args: &'a Args, at: usize, name: &str) -> Option<&'a Value> {
    let named = args.kw.iter().find(|(n, _)| &**n == name);
    args.pos.get(at).or(named.map(|(_, v)| v))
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

/// What is asked of a group: its records, how many they are, or all that a field
/// has in them, where a record that a field leads to is its number.
enum Aggregate {
    Records,
    Count,
    All(String),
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
    let mut asked = Vec::new();
    for one in iter(what)?.collect()? {
        let known = match &one {
            Value::Str(spec) if &**spec == "id:recordset" => Some(Aggregate::Records),
            Value::Str(spec) if &**spec == "id:count" => Some(Aggregate::Count),
            Value::Str(spec) => spec
                .strip_suffix(":array_agg")
                .map(|field| Aggregate::All(field.to_owned())),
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
            let field = match field {
                Aggregate::Records => {
                    let env = Rc::clone(&records.env);
                    key.push(Value::records(&records.model, ids.clone(), env));
                    continue;
                }
                Aggregate::Count => {
                    let count = i64::try_from(ids.len());
                    key.push(Value::Int(
                        count.map_err(|e| Exc::type_error(e.to_string()))?,
                    ));
                    continue;
                }
                Aggregate::All(field) => field,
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

/// `_bus_send(type, message)` of partners, or of users, for whom Odoo takes their partners:
/// it writes down what it tells their browsers, and they are told when they next ask. To wake them it has its own server.
fn tell_browsers(store: &Store, ctx: &Ctx, of: &Records, args: Args) -> R {
    let [kind, message] = &*args.pos else {
        return Err(Exc::not_lowered("what a browser is told"));
    };
    let partners = match &*of.model {
        "res.partner" => of.ids.to_vec(),
        "res.users" => {
            let users = Value::records("res.users", of.ids.to_vec(), Rc::clone(&of.env));
            match ops::attr(ctx, &users, "partner_id")? {
                Value::Records(partners) => partners.ids.to_vec(),
                _ => Vec::new(),
            }
        }
        _ => Vec::new(),
    };
    // Odoo tells each record by itself, and two users can share a partner.
    if partners.len() != of.ids.len() || !args.kw.is_empty() {
        return Err(Exc::not_lowered(format!("{}._bus_send()", of.model)));
    }
    let mut said = Dict::default();
    said.insert(Value::str("type"), kind.clone())?;
    said.insert(Value::str("payload"), message.clone())?;
    let parts = Value::tuple(vec![Value::str(","), Value::str(":")]);
    let said = Args::new().pos(Value::dict(said)).kw("separators", parts);
    let said = builtins::call(ctx, "json.dumps", said)?;
    let sql = "INSERT INTO bus_bus (channel, message, create_uid, write_uid, create_date, write_date)
               SELECT format('[%%s,\"res.partner\",%%s]', to_json(current_database()::text), id), %s, %s, %s,
                      now() AT TIME ZONE 'UTC', now() AT TIME ZONE 'UTC' FROM unnest(%s) id RETURNING id";
    let user = ops::attr(ctx, &Value::Env(Rc::clone(&of.env)), "uid")?;
    let ids = Value::list(partners.iter().map(|id| Value::Int(*id)).collect());
    store.ask(sql, &Value::list(vec![said, user.clone(), user, ids]))?;
    Ok(Value::None)
}

/// What the company of a session has set for new records.
fn of_company(ctx: &Ctx, records: &Records, field: &'static str) -> R {
    let company = ops::attr(ctx, &Value::Env(Rc::clone(&records.env)), "company")?;
    ops::attr(ctx, &company, field)
}

/// The answers, by method.
pub(crate) fn answers() -> BTreeMap<&'static str, Answer> {
    [
        ("_read_group", grouped as Answer),
        ("_increase_rank", raise_rank),
        ("_get_asset_links", crate::qweb::asset_links),
        ("_get_error_info", crate::qweb::failed),
        ("_generate_code", crate::qweb::forbidden),
        ("get_wkhtmltopdf_state", |_, _, _, _| Ok(Value::str("ok"))),
        ("default ir.attachment.company_id", |_, ctx, records, _| {
            ops::attr(ctx, &Value::Env(Rc::clone(&records.env)), "company")
        }),
        ("default snailmail.letter.color", |_, ctx, records, _| {
            of_company(ctx, records, "snailmail_color")
        }),
        ("default snailmail.letter.cover", |_, ctx, records, _| {
            of_company(ctx, records, "snailmail_cover")
        }),
        ("default snailmail.letter.duplex", |_, ctx, records, _| {
            of_company(ctx, records, "snailmail_duplex")
        }),
        ("_prepare_html", files::whole),
        ("_run_wkhtmltopdf", files::printed),
        ("_compute_checksum", files::checksum),
        ("_storage", files::storage),
        ("_get_path", files::path),
        ("_file_read", files::read),
        ("_file_write", files::write),
        ("_file_delete", files::delete),
        // It stays in Odoo's queue, from which whoever sends takes it.
        ("send_after_commit", |_, _, _, _| Ok(Value::None)),
        ("_bus_send", tell_browsers),
        ("_synchronize_from_moves", of_nothing),
        ("action_undo_reconciliation", of_nothing),
        ("clear_cache", |store, ctx, _, args| {
            let names = args.pos.iter().map(ruff_python_polyfill::format::str);
            let mut names: Vec<String> = names.collect();
            if names.is_empty() {
                names.push("default".to_owned());
            }
            store.forgets(names);
            ctx.forget();
            Ok(Value::None)
        }),
    ]
    .into()
}

/// The number that `python-stdnum` is asked of, `None` for what is no text. It
/// takes many other characters for one of ASCII.
fn number(args: &Args) -> R<Option<String>> {
    match args.pos.first() {
        Some(Value::Str(number)) if number.is_ascii() => Ok(Some(number.to_string())),
        Some(Value::Bool(_) | Value::None) => Ok(None),
        other => Err(Exc::not_lowered(format!("stdnum of {other:?}"))),
    }
}

/// `stdnum.be.vat.compact(number)`: the ten digits of a Belgian enterprise.
fn belgian(number: &str) -> String {
    let kept = number.chars().filter(|c| !" -./".contains(*c));
    let kept = kept.collect::<String>().to_uppercase();
    let kept = kept.trim();
    let kept = kept.strip_prefix("BE").unwrap_or(kept);
    let kept = match kept.strip_prefix("(0)") {
        Some(rest) => format!("0{rest}"),
        None => kept.to_owned(),
    };
    // It had nine once.
    let nought = if kept.len() == 9 { "0" } else { "" };
    format!("{nought}{kept}")
}

fn is_belgian(number: &str) -> bool {
    let number = belgian(number);
    let digits = number.len() == 10 && number.bytes().all(|b| b.is_ascii_digit());
    let value = |text: &str| text.parse::<u64>().unwrap_or(1);
    digits && value(&number) > 0 && (value(&number[..8]) + value(&number[8..])) % 97 == 0
}

/// Whether the last of these digits checks the others, by Luhn.
fn luhn(digits: &str) -> bool {
    let of = |(at, digit): (usize, u8)| match (u32::from(digit - b'0'), at % 2) {
        (digit, 0) => digit,
        (digit, _) => digit * 2 / 10 + digit * 2 % 10,
    };
    digits.bytes().rev().enumerate().map(of).sum::<u32>() % 10 == 0
}

/// `stdnum.fr.siret.is_valid(number)`: the fourteen digits of a French
/// establishment, of which nine are those of its enterprise.
fn is_french(number: &str) -> bool {
    let kept = number.replace([' ', '.'], "");
    let kept = kept.trim();
    if kept.len() != 14 || !kept.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    // Those of the post office but its head office have a rule of their own.
    let post = kept.starts_with("356000000") && kept != "35600000000048";
    let sum = || kept.bytes().map(|b| u32::from(b - b'0')).sum::<u32>();
    let whole = if post { sum() % 5 == 0 } else { luhn(kept) };
    whole && luhn(&kept[..9])
}

/// `stdnum.no.mva.is_valid(number)`: nine digits, of which the last checks the
/// others, and `MVA`.
fn is_norwegian(number: &str) -> bool {
    let kept = number.replace(' ', "").to_uppercase();
    let kept = kept.trim();
    let kept = kept.strip_prefix("NO").unwrap_or(kept);
    let Some(digits) = kept.strip_suffix("MVA").map(str::trim) else {
        return false;
    };
    let weights = [3, 2, 7, 6, 5, 4, 3, 2, 1];
    let sum = weights.iter().zip(digits.bytes());
    let sum: u32 = sum.map(|(w, b)| w * u32::from(b.wrapping_sub(b'0'))).sum();
    digits.len() == 9 && digits.bytes().all(|b| b.is_ascii_digit()) && sum.is_multiple_of(11)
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
    let day = match args.pos.first() {
        // Of a time babel takes the day.
        Some(Value::DateTime(time)) => Some(Value::Date(time.date)),
        other => other.cloned(),
    };
    let given = (day, named(&args, 1, "format"), named(&args, 2, "locale"));
    match given {
        (Some(Value::Date(date)), Some(Value::Str(pattern)), Some(Value::Str(locale))) => {
            Ok(Value::str(crate::locale::date(date, pattern, locale)?))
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
        // What the Python that stands in for a library does not know.
        ("odoo_rs.refused", |_, _, args| {
            let what = args.pos.first().map(format::str);
            Err(Exc::not_lowered(what.unwrap_or_default()))
        }),
        // It raises for a module among the values, which no value here is.
        ("odoo.tools.safe_eval.check_values", |_, _, args| {
            Ok(args.pos.into_iter().next().unwrap_or(Value::None))
        }),
        ("werkzeug.datastructures.iter_multi_items", multi_items),
        ("stdnum.iso7064.mod_97_10.calc_check_digits", check_digits),
        ("stdnum.be.vat.compact", |_, _, args| {
            let number = number(&args)?;
            let number = number.ok_or_else(|| Exc::not_lowered("compact() of no text"))?;
            Ok(Value::str(belgian(&number)))
        }),
        ("stdnum.be.vat.is_valid", |_, _, args| {
            Ok(Value::Bool(number(&args)?.is_some_and(|n| is_belgian(&n))))
        }),
        ("stdnum.fr.siret.is_valid", |_, _, args| {
            Ok(Value::Bool(number(&args)?.is_some_and(|n| is_french(&n))))
        }),
        ("stdnum.no.mva.is_valid", |_, _, args| {
            Ok(Value::Bool(
                number(&args)?.is_some_and(|n| is_norwegian(&n)),
            ))
        }),
        ("email.utils.getaddresses", crate::mail::addresses),
        ("html.unescape", crate::mail::unescape),
        // Where it failed, for a log that nobody keeps here.
        ("traceback.format_exc", |_, _, _| Ok(Value::str(""))),
        ("lxml.html.fragment_fromstring", crate::qweb::fragment),
        ("idna.encode", crate::mail::idna),
        (
            "odoo.tools.generate_tracking_message_id",
            crate::mail::message_id,
        ),
        ("uuid.uuid4", uuid),
        ("odoo_rs.pdf_with", files::with),
        ("odoo_rs.pdf_files", files::within),
        ("mimetypes.guess_type", files::kind_by_name),
        ("odoo.tools.mimetypes.guess_mimetype", files::kind),
        ("base64.b64encode", files::encoded),
        ("base64.b64decode", files::decoded),
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The answers are those of python-stdnum.
    #[test]
    fn numbers_of_establishments() {
        for (text, valid) in [
            ("73282932000074", true),
            ("732 829 320 00074", true),
            ("732.829.320.00079", false),
            ("", false),
            ("x", false),
            ("7328293200007", false),
            ("35600000000048", true),
            ("35600000049837", true),
            ("35600000000001", true),
            ("356000000 49838", false),
            ("11000201100044", true),
            ("33417522101010", true),
            ("14000000000000", false),
            ("39825979619074", true),
            ("39825979700015", false),
            ("48337887362325", true),
            ("48337887400018", false),
            ("86012904804798", true),
            ("86012904900018", false),
            ("66697251802736", true),
            ("66697251900019", false),
            ("46468695589692", true),
            ("46468695600010", false),
            ("35049258399134", true),
            ("35049258400015", false),
        ] {
            assert_eq!(is_french(text), valid, "{text}");
        }
    }

    /// What python-stdnum has for a number: as a Belgian one, whether it is one,
    /// and whether it is a Norwegian one.
    #[test]
    fn numbers_of_enterprises() {
        for (text, compact, of_belgium, of_norway) in [
            ("BE403019261", "0403019261", true, false),
            ("(0)403019261", "0403019261", true, false),
            ("be 0428.759-497/", "0428759497", true, false),
            ("BE 428759497", "0428759497", true, false),
            ("BE431150351", "0431150351", false, false),
            ("x", "X", false, false),
            ("", "", false, false),
            ("0000000000", "0000000000", false, false),
            ("NO 995 525 828 MVA", "NO995525828MVA", false, true),
            ("995525829MVA", "995525829MVA", false, false),
            ("NO179728982MVA", "NO179728982MVA", false, true),
            ("no995525828mva", "NO995525828MVA", false, true),
            ("995525828", "0995525828", false, false),
            ("MVA", "MVA", false, false),
            ("NO99552582 8MVA", "NO995525828MVA", false, true),
            ("BE3193907122", "3193907122", true, false),
            ("NO982597919MVA", "NO982597919MVA", false, true),
            ("BE8128219324", "8128219324", true, false),
            ("NO074833780MVA", "NO074833780MVA", false, true),
            ("BE7377024600", "7377024600", true, false),
            ("NO762328607MVA", "NO762328607MVA", false, true),
            ("BE9011532206", "9011532206", true, false),
            ("NO129040475MVA", "NO129040475MVA", false, true),
            ("BE7982592828", "7982592828", true, false),
            ("NO666972511MVA", "NO666972511MVA", false, true),
            ("BE0481662210", "0481662210", true, false),
            ("NO273464689MVA", "NO273464689MVA", false, true),
            ("BE5179009251", "5179009251", true, false),
            ("NO9589693510MVA", "NO9589693510MVA", false, false),
            ("BE9153409255", "9153409255", true, false),
            ("NO049258992MVA", "NO049258992MVA", false, true),
            ("BE1396881855", "1396881855", true, false),
            ("NO394411779MVA", "NO394411779MVA", false, true),
            ("BE1188069757", "1188069757", true, false),
            ("NO516204664MVA", "NO516204664MVA", false, true),
            ("BE1596080065", "1596080065", true, false),
            ("NO099069589MVA", "NO099069589MVA", false, true),
            ("BE3745661037", "3745661037", true, false),
            ("NO830401199MVA", "NO830401199MVA", false, true),
            ("BE7188408593", "7188408593", true, false),
            ("NO036494204MVA", "NO036494204MVA", false, true),
        ] {
            let here = (belgian(text), is_belgian(text), is_norwegian(text));
            assert_eq!(here, (compact.to_owned(), of_belgium, of_norway), "{text}");
        }
        let other = Args::new().pos(Value::str("BE\u{2013}1"));
        assert!(number(&other).is_err());
    }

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

    /// `html2plaintext` and the converter of a field with HTML, which are
    /// compiled, on what stands in for lxml. The answers are Odoo's (`scripts/oracle/lxml_small.py`).
    #[test]
    fn the_text_of_tidy_html() {
        let functions = functions(true);
        let store = Store::new(od_orm::Setup {
            functions,
            registry: crate::registry().unwrap().into(),
            ..Default::default()
        });
        let ctx = Ctx::new(store.host(), od_generated::METHODS, 12);
        let ctx = ctx
            .with_classes(od_generated::CLASSES)
            .with_names(od_generated::NAMES);
        let converter = Value::records("ir.qweb.field.html", Vec::new(), store.env());
        let field = |html: &str| {
            let given = Args::new().pos(Value::str(html)).pos(Value::None);
            ops::call_method(&ctx, &converter, "value_to_html", given)
        };
        let plain = |html: &str| {
            od_generated::odoo_tools_mail__html2plaintext(&ctx, Args::new().pos(Value::str(html)))
        };
        let answers = include_str!("../tests/fixtures/plain.ndjson");
        for line in answers.lines() {
            let (html, expected, shown): (String, String, String) =
                serde_json::from_str(line).unwrap();
            let here = plain(&html).unwrap();
            assert!(here.py_eq(&Value::str(&*expected)), "{html:?} {here:?}");
            let here = field(&html).unwrap();
            assert!(here.py_eq(&Value::str(&*shown)), "{html:?} {here:?}");
        }
        assert!(answers.lines().count() > 1500);
        // What a field with HTML gives is a text of another kind.
        for of in ["<p>a</p>", "<body><p>a</p></body>"] {
            let given = Args::new().pos(Value::Markup(of.into()));
            let here = od_generated::odoo_tools_mail__html2plaintext(&ctx, given);
            assert!(here.unwrap().py_eq(&Value::str("a")), "{of}");
        }
        for untidy in [
            "<p>a",
            "a</p>",
            "<p><div>a</div></p>",
            "<a><a>b</a></a>",
            "&euro;",
            "<x>a</x>",
        ] {
            let refused = plain(untidy).unwrap_err();
            assert_eq!(&*refused.kind, "NotLoweredError", "{untidy}");
        }
    }
}
