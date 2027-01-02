//! What Odoo's compiled methods ask of the world besides records: settings,
//! rights, texts for people, and the queries that `odoo.toml` leaves out.

use std::collections::BTreeMap;
use std::rc::Rc;

use od_orm::{Answer, Function, Store};
use ruff_python_polyfill::{
    builtins, format, iter, ops, Args, Ctx, DateTime, Dict, Exc, Records, Value, R,
};

use crate::{files, Servers};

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

/// `res.partner._check_vies_iap()`, which sends the tax number of a partner to a server of
/// Odoo's. None is sent here; where there is no network, Odoo says that it failed.
fn ask_vies(_: &Store, ctx: &Ctx, _: &Records, _: Args) -> R {
    let asked = Args::new().pos(Value::str("https://vies.api.odoo.com"));
    match ctx.host.function(ctx, "odoo_rs.fetched", asked) {
        Err(why) if &*why.kind == "requests.exceptions.RequestException" => Ok(Value::str("fault")),
        other => other,
    }
}

/// The answers, by method.
pub(crate) fn answers() -> BTreeMap<&'static str, Answer> {
    [
        ("_increase_rank", raise_rank as Answer),
        ("_check_vies_iap", ask_vies),
        ("_check_phonenumbers_import", |_, _, _, _| Ok(Value::None)),
        ("_get_asset_links", crate::qweb::asset_links),
        ("_get_error_info", crate::qweb::failed),
        ("_generate_code", crate::qweb::forbidden),
        ("get_wkhtmltopdf_state", |_, _, _, _| Ok(Value::str("ok"))),
        // `_lang_get` of `res_partner.py`.
        ("selection res.partner.lang", |_, ctx, records, _| {
            let env = Value::Env(Rc::clone(&records.env));
            let languages = ops::getitem(ctx, &env, &Value::str("res.lang"))?;
            ops::call_method(ctx, &languages, "get_installed", Args::new())
        }),
        // `self.env['res.partner.bank'].get_available_qr_methods_in_sequence()`
        (
            "selection account.move.qr_code_method",
            |_, ctx, records, _| {
                let env = Value::Env(Rc::clone(&records.env));
                let banks = ops::getitem(ctx, &env, &Value::str("res.partner.bank"))?;
                let name = "get_available_qr_methods_in_sequence";
                ops::call_method(ctx, &banks, name, Args::new())
            },
        ),
        // `self._domain_pricelist_rule_ids()`
        (
            "domain product.template.pricelist_rule_ids",
            |_, ctx, records, _| {
                let records = Value::Records(Rc::new(records.clone()));
                ops::call_method(ctx, &records, "_domain_pricelist_rule_ids", Args::new())
            },
        ),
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

/// `odoo_rs.phone_number(number, region)`: what Google's library says of a telephone
/// number, as vendor/python/phone_small.py takes it, or why it is none.
fn phone_number(_: &Store, _: &Ctx, args: Args) -> R {
    use rlibphonenumber::enums::Region;
    use rlibphonenumber::{
        NumberLengthType, PhoneNumberFormat as Format, ValidationError, PHONE_NUMBER_UTIL,
    };
    let [Value::Str(number), region] = &args.pos[..] else {
        return Err(Exc::type_error("a telephone number is a text"));
    };
    let region = match region {
        Value::Str(region) => region.parse::<Region>().ok(),
        _ => None,
    };
    let known = match PHONE_NUMBER_UTIL.parse_and_keep_raw_input(&**number, region) {
        Ok(known) => known,
        Err(why) => return Ok(Value::str(why.to_string())),
    };
    let formats = [
        Format::E164,
        Format::International,
        Format::National,
        Format::RFC3966,
    ];
    let format = |how| Value::str(PHONE_NUMBER_UTIL.format(&known, how).into_owned());
    // By their numbers in `phonenumbers.ValidationResult`.
    let reason = match PHONE_NUMBER_UTIL.is_possible_number_with_reason(&known) {
        Ok(NumberLengthType::IsPossible) => 0,
        Ok(NumberLengthType::IsPossibleLocalOnly) => 4,
        Err(ValidationError::InvalidCountryCode) => 1,
        Err(ValidationError::TooShort) => 2,
        Err(ValidationError::TooLong) => 3,
        Err(ValidationError::InvalidLength) => 5,
    };
    Ok(Value::list(vec![
        Value::Int(known.country_code.into()),
        Value::list(formats.into_iter().map(format).collect()),
        Value::Int(reason),
        Value::Bool(PHONE_NUMBER_UTIL.is_valid_number(&known)),
    ]))
}

/// The server that a request goes to, for what is said of it.
fn server_of(args: &Args) -> String {
    let Some(Value::Str(url)) = args.pos.first() else {
        return "another server".to_owned();
    };
    let host = url.split_once("://").map_or(&**url, |(_, rest)| rest);
    host.split(['/', '?']).next().unwrap_or(host).to_owned()
}

/// The servers of Odoo that say whether a contact is in the Peppol network, and what of
/// them says so.
const LOOKUPS: [&str; 2] = [
    "https://peppol.api.odoo.com/api/peppol/1/lookup?",
    "https://peppol.test.odoo.com/api/peppol/1/lookup?",
];

thread_local! {
    /// How that is asked in the session of this thread.
    static ASKS: std::cell::Cell<Option<crate::Ask>> = const { std::cell::Cell::new(None) };
}

/// The status and the text of a page and whether that is JSON, of those servers only.
fn looked_up(store: &Store, ctx: &Ctx, args: Args) -> R {
    let url = match args.pos.first() {
        Some(Value::Str(url)) if LOOKUPS.iter().any(|known| url.starts_with(known)) => url,
        _ => return no_request(store, ctx, args),
    };
    let ask = ASKS.get().ok_or_else(|| Exc::not_lowered("a way to ask"))?;
    match ask(url) {
        Ok((status, text)) => {
            let is_json = serde_json::from_str::<serde_json::Value>(&text).is_ok();
            Ok(Value::tuple(vec![
                Value::Int(status.into()),
                Value::str(text),
                Value::Bool(is_json),
            ]))
        }
        Err(why) => Err(Exc::new("requests.exceptions.RequestException", why)),
    }
}

/// A question to a server that nothing here sends.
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

/// The name of a time zone as PostgreSQL has it. `pytz` does not mind its case
/// either.
fn zone_named(store: &Store, _: &Ctx, args: Args) -> R {
    let name = args.pos.into_iter().next().unwrap_or(Value::None);
    let sql = "SELECT name FROM pg_timezone_names WHERE lower(name) = lower(%s) LIMIT 1";
    let rows = store.ask(sql, &Value::list(vec![name]))?;
    Ok(rows.into_iter().flatten().next().unwrap_or(Value::None))
}

/// What the clock of a zone shows at a time of UTC.
fn wall_time(store: &Store, _: &Ctx, args: Args) -> R {
    let sql = "SELECT to_char((%s::timestamp AT TIME ZONE 'UTC') AT TIME ZONE %s, 'YYYY-MM-DD HH24:MI:SS.US')";
    let rows = store.ask(sql, &Value::list(args.pos.to_vec()))?;
    match rows.into_iter().flatten().next() {
        Some(Value::Str(time)) => Ok(Value::DateTime(DateTime::parse(&time)?.into())),
        other => Err(Exc::not_lowered(format!("the wall time {other:?}"))),
    }
}

/// `babel.dates.format_datetime(time, pattern, locale=locale)`.
fn formatted_time(_: &Store, _: &Ctx, args: Args) -> R {
    match &args.pos[..] {
        [Value::DateTime(time), Value::Str(pattern), Value::Str(locale)] => {
            Ok(Value::str(crate::locale::time(time, pattern, locale)?))
        }
        other => Err(Exc::not_lowered(format!(
            "babel's format_datetime() of {other:?}"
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

/// `random.randint(a, b)`, drawn by the database as well.
fn randint(store: &Store, _: &Ctx, args: Args) -> R {
    let [Value::Int(from), Value::Int(to)] = args.pos[..] else {
        return Err(Exc::type_error("randint() takes two whole numbers"));
    };
    let sql = format!("SELECT {from} + floor(random() * ({to} - {from} + 1))::bigint");
    let rows = store.ask(&sql, &Value::list(Vec::new()))?;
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

/// A session that was kept asks as the one who takes it over says.
pub(crate) fn ask_by(servers: Servers) {
    ASKS.set(match servers {
        Servers::Peppol(ask) => Some(ask),
        _ => None,
    });
}

/// The functions of Odoo that are not compiled, by name.
pub(crate) fn functions(servers: Servers) -> BTreeMap<&'static str, Function> {
    let fetched: Function = match servers {
        Servers::Unasked => no_request,
        Servers::Unreachable => unreachable,
        Servers::Peppol(_) => looked_up,
    };
    ask_by(servers);
    let may_look_up: Function = match servers {
        Servers::Unasked => |_, _, _| Ok(Value::Bool(false)),
        _ => |_, _, _| Ok(Value::Bool(true)),
    };
    [
        ("odoo_rs.fetched", fetched),
        ("odoo_rs.may_look_up", may_look_up),
        ("babel.dates.format_date", format_date),
        ("odoo.tools.misc.babel_locale_parse", locale_of),
        ("odoo_rs.zone_named", zone_named),
        ("odoo_rs.wall_time", wall_time),
        ("odoo_rs.formatted_time", formatted_time),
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
        ("odoo_rs.phone_number", phone_number),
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
        ("random.randint", randint),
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

    fn store() -> Store {
        Store::new(od_orm::Setup {
            functions: functions(Servers::Unreachable),
            registry: crate::registry().unwrap().into(),
            ..Default::default()
        })
    }

    fn context(store: &Store) -> Ctx {
        let ctx = Ctx::new(store.host(), od_generated::METHODS, 12);
        ctx.with_classes(od_generated::CLASSES)
            .with_names(od_generated::NAMES)
    }

    /// Only the servers of Odoo that know the Peppol network are asked, and only where
    /// somebody said that they may be.
    #[test]
    fn which_servers_are_asked() {
        let ask: crate::Ask = |url| {
            assert!(LOOKUPS.iter().any(|known| url.starts_with(known)), "{url}");
            Ok((502, "<html>".to_owned()))
        };
        let lookup = format!("{}peppol_identifier=0208%3A0477472701", LOOKUPS[0]);
        let others = [
            "https://vies.api.odoo.com",
            "https://peppol.api.odoo.com/api/peppol/1/send_document?a=b",
            "https://peppol.api.odoo.com.example.com/api/peppol/1/lookup?a=b",
        ];
        for (servers, may) in [
            (Servers::Unasked, false),
            (Servers::Unreachable, true),
            (Servers::Peppol(ask), true),
        ] {
            let store = Store::new(od_orm::Setup {
                functions: functions(servers),
                registry: crate::registry().unwrap().into(),
                ..Default::default()
            });
            let ctx = context(&store);
            let of = |name: &str, args| ctx.host.function(&ctx, name, args);
            let get = |url: &str| of("odoo_rs.fetched", Args::new().pos(Value::str(url)));
            let allowed = of("odoo_rs.may_look_up", Args::new()).unwrap();
            assert_eq!(allowed.truthy(), may);
            match servers {
                Servers::Peppol(_) => {
                    let answer = [Value::Int(502), Value::str("<html>"), Value::Bool(false)];
                    let answer = Value::tuple(answer.to_vec());
                    assert!(get(&lookup).unwrap().py_eq(&answer));
                    // Somebody else goes on with the session.
                    ask_by(Servers::Peppol(|_| Err("not now".to_owned())));
                    let why = get(&lookup).unwrap_err();
                    assert_eq!(&*why.kind, "requests.exceptions.RequestException");
                }
                _ => assert!(get(&lookup).is_err()),
            }
            for other in others {
                let none = matches!(servers, Servers::Unreachable);
                let why = get(other).unwrap_err();
                assert_eq!(&*why.kind != "NotLoweredError", none, "{other}: {why:?}");
            }
        }
    }

    /// python-stdnum is compiled. The answers are its own (`scripts/oracle/number_answers.py`).
    #[test]
    fn tax_numbers() {
        let store = store();
        let ctx = context(&store);
        let (mut valid, mut all, mut others) = (0, 0, Vec::new());
        for line in include_str!("../tests/fixtures/tax_numbers.ndjson").lines() {
            let given: Vec<serde_json::Value> = serde_json::from_str(line).unwrap();
            let text = |at: usize| Value::str(given[at].as_str().unwrap());
            let asked = Args::new().pos(text(0)).pos(text(1));
            let module = od_generated::stdnum_countries__get_cc_module(&ctx, asked).unwrap();
            for (name, expected) in ["is_valid", "compact", "format"]
                .into_iter()
                .zip(&given[3..])
            {
                if expected.is_null() {
                    let none = builtins::call(
                        &ctx,
                        "getattr",
                        Args::new()
                            .pos(module.clone())
                            .pos(Value::str(name))
                            .pos(Value::None),
                    );
                    assert!(matches!(none, Ok(Value::None)), "{line}");
                    continue;
                }
                let here = ops::call_method(&ctx, &module, name, Args::new().pos(text(2)));
                match (here, expected.get(0)) {
                    (Ok(here), Some(expected)) if here.py_eq(&crate::decode_json(expected)) => {
                        valid += usize::from(name == "is_valid" && here.truthy());
                    }
                    (Err(why), None) if &*why.kind != "NotLoweredError" => {}
                    (here, _) => others.push(format!("{line} {name} {here:?}")),
                }
            }
            all += 1;
        }
        let some = &others[..others.len().min(20)];
        assert!(others.is_empty(), "{} {}", others.len(), some.join("\n"));
        assert!(valid > 500 && all > valid + 500, "{valid} of {all}");
    }

    /// How Python reads addresses is compiled, and what Odoo makes of a website. The answers
    /// are Odoo's (`scripts/oracle/text_answers.py`).
    #[test]
    fn addresses_and_websites() {
        let store = store();
        let ctx = context(&store);
        let compare = |answers: &str, here: &dyn Fn(Value) -> R| {
            let (mut raised, mut others) = (0, Vec::new());
            for line in answers.lines() {
                let given: serde_json::Value = serde_json::from_str(line).unwrap();
                match (here(crate::decode_json(&given[0])), given[1].get(0)) {
                    (Ok(here), Some(expected)) if same(&here, expected) => {}
                    (Err(why), None) if &*why.kind != "NotLoweredError" => raised += 1,
                    (here, _) => others.push(format!("{line} {here:?}")),
                }
            }
            let some = &others[..others.len().min(20)];
            assert!(others.is_empty(), "{} {}", others.len(), some.join("\n"));
            raised
        };
        compare(
            include_str!("../tests/fixtures/addresses.ndjson"),
            &|text| od_generated::odoo_tools_mail__email_split_tuples(&ctx, Args::new().pos(text)),
        );
        let raised = compare(include_str!("../tests/fixtures/websites.ndjson"), &|text| {
            let asked = Args::new().pos(Value::None).pos(text);
            od_generated::res_partner___clean_website(&ctx, asked)
        });
        assert!(raised > 5);
    }

    /// A country has methods of its own for its tax numbers, which are asked for by name.
    /// The answers are Odoo's (`scripts/oracle/vat_answers.py`).
    #[test]
    fn tax_numbers_of_a_country() {
        let store = store();
        let ctx = context(&store);
        let none = Value::records("res.partner", Vec::new(), Rc::default());
        let (mut valid, mut others) = (0, Vec::new());
        for line in include_str!("../tests/fixtures/vat.ndjson").lines() {
            let given: Vec<serde_json::Value> = serde_json::from_str(line).unwrap();
            let asked = || {
                let text = |at: usize| Value::str(given[at].as_str().unwrap());
                Args::new().pos(none.clone()).pos(text(0)).pos(text(1))
            };
            let checked = od_generated::res_partner___check_vat_number(&ctx, asked());
            let checked = checked.map(|checked| Value::Bool(checked.truthy()));
            let written = od_generated::res_partner___format_vat_number(&ctx, asked());
            for (here, expected) in [checked, written].into_iter().zip(&given[2..]) {
                match (here, expected.get(0)) {
                    (Ok(here), Some(expected)) if same(&here, expected) => {
                        valid += usize::from(matches!(here, Value::Bool(true)));
                    }
                    (Err(why), None) if &*why.kind != "NotLoweredError" => {}
                    // Which letters and digits there are besides is not known here.
                    (Err(why), _) if why.message.ends_with("beyond ASCII") => {}
                    (here, _) => others.push(format!("{line} {here:?}")),
                }
            }
        }
        let some = &others[..others.len().min(20)];
        assert!(others.is_empty(), "{} {}", others.len(), some.join("\n"));
        assert!(valid > 500, "{valid}");
    }

    /// Whether it is this in JSON, where a tuple is a list.
    fn same(value: &Value, json: &serde_json::Value) -> bool {
        match (value, json) {
            (Value::Tuple(_) | Value::List(_), serde_json::Value::Array(all)) => {
                let here = ruff_python_polyfill::iter(value)
                    .unwrap()
                    .collect()
                    .unwrap();
                here.len() == all.len() && here.iter().zip(all).all(|(a, b)| same(a, b))
            }
            _ => value.py_eq(&crate::decode_json(json)),
        }
    }

    /// The answers are those of `phonenumbers` (`scripts/oracle/number_answers.py`).
    #[test]
    fn telephone_numbers() {
        let store = store();
        let ctx = context(&store);
        let mut known = 0;
        for line in include_str!("../tests/fixtures/telephone_numbers.ndjson").lines() {
            let given: serde_json::Value = serde_json::from_str(line).unwrap();
            let asked = Args::new()
                .pos(crate::decode_json(&given[0]))
                .pos(crate::decode_json(&given[1]));
            let here = phone_number(&store, &ctx, asked).unwrap();
            if given[2].is_null() {
                assert!(matches!(here, Value::Str(_)), "{line} {here:?}");
            } else {
                assert!(
                    here.py_eq(&crate::decode_json(&given[2])),
                    "{line} {here:?}"
                );
                known += 1;
            }
        }
        assert!(known > 1000);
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
        let functions = functions(Servers::Unreachable);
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
