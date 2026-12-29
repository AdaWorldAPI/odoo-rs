//! The templates of a move's document. Odoo makes Python of a template, and that
//! is compiled here (`harvest/qweb`). A database can have changed a template or
//! an addon can add to it, so each is compared with what was compiled first.

use std::collections::BTreeSet;

use od_orm::Store;
use ruff_python_polyfill::{format, Args, Ctx, Dict, Exc, Records, Value, R};

/// Each template by its key: languages and the sum of its views in them.
const KNOWN: &str = include_str!("../../../harvest/qweb/templates.tsv");
/// How the sums are made, as the exporter does.
const SUMS: &str = include_str!("../../../scripts/oracle/templates.sql");
/// Whether a bundle of files has styles and scripts.
const BUNDLES: &str = include_str!("../../../harvest/qweb/bundles.tsv");
/// Noted of a store that is asked for something by name, which no action is: why
/// it can make no document, or `None`.
pub(crate) const ASKED: &str = "asked by name";
const NOTE: &str = "templates";
/// Noted of a store: the templates that a database has only in English, though
/// it is asked for another language, each as its key and that language.
const IN_ENGLISH: &str = "templates in English";

fn known() -> impl Iterator<Item = [&'static str; 3]> {
    let lines = KNOWN.lines().filter(|line| !line.starts_with('#'));
    lines.skip(1).filter_map(|line| {
        let mut cells = line.split('\t');
        Some([cells.next()?, cells.next()?, cells.next()?])
    })
}

/// `ir.qweb._get_asset_links(bundle, css, js, ..., autoprefix)`: where the files
/// of a bundle are. Odoo puts them together when they are first asked for, keeps
/// them as an attachment, and has in the address when the files of its server
/// were changed. Without the attachment the address asks for any version, which
/// Odoo's server knows how to answer (`ANY_UNIQUE`).
pub(crate) fn asset_links(store: &Store, _: &Ctx, _: &Records, args: Args) -> R {
    let given = |name: &str| args.kw.iter().find(|(n, _)| &**n == name).map(|(_, v)| v);
    let Some(Value::Str(bundle)) = args.pos.first().or(given("bundle")) else {
        return Err(Exc::type_error("_get_asset_links() takes a bundle"));
    };
    if args.pos.len() > 1 || given("debug").is_some_and(Value::truthy) {
        return Err(Exc::not_lowered("assets for a debugger"));
    }
    let mut rows = BUNDLES.lines().map(|line| line.split('\t'));
    let Some(has) = rows.find(|row| row.clone().next() == Some(&**bundle)) else {
        return Err(Exc::not_lowered(format!("the bundle {bundle}")));
    };
    let prefixed = given("autoprefix").is_some_and(Value::truthy);
    let mut links = Vec::new();
    for (kind, has) in ["css", "js"].into_iter().zip(has.skip(1)) {
        if has == "0" || !given(kind).is_none_or(Value::truthy) {
            continue;
        }
        let of = if prefixed && kind == "css" {
            ".autoprefixed"
        } else {
            ""
        };
        let file = format!("{bundle}{of}.min.{kind}");
        let made = made(store, &file)?;
        links.push(made.unwrap_or_else(|| Value::str(format!("/web/assets/_______/{file}"))));
    }
    Ok(Value::list(links))
}

/// `ir.qweb._get_error_info(error, stack, frame)`: Odoo tells where in the template
/// it failed, from Python's own frames. Here it is told what failed.
pub(crate) fn failed(_: &Store, _: &Ctx, _: &Records, args: Args) -> R {
    let error = args.pos.first().map_or_else(String::new, format::repr);
    Err(Exc::not_lowered(format!("a template that fails: {error}")))
}

/// The address of a file that Odoo has put together, the last one.
fn made(store: &Store, file: &str) -> R<Option<Value>> {
    let sql = "SELECT url FROM ir_attachment WHERE name = %s AND url LIKE '/web/assets/%%' ORDER BY id DESC LIMIT 1";
    let rows = store.ask(sql, &Value::list(vec![Value::str(file)]))?;
    Ok(rows.into_iter().flatten().next())
}

/// `template_text(key, language, text)`: what a template says in the language that
/// it was loaded in. A text that a language does not have stays as it is, and so
/// do all where the database has no translation of the template.
pub(crate) fn template_text(store: &Store, _: &Ctx, args: Args) -> R {
    let [Value::Str(key), language, text @ Value::Str(term)] = &*args.pos else {
        return Err(Exc::type_error(
            "template_text() takes a key, a language and a text",
        ));
    };
    let said = match language {
        Value::Str(language) if !in_english(store, key, language) => {
            crate::i18n::text(key, language, term)
        }
        _ => None,
    };
    Ok(said.map_or_else(|| text.clone(), Value::str))
}

fn in_english(store: &Store, key: &str, language: &str) -> bool {
    let noted = store.noted(IN_ENGLISH, 0);
    let place = Value::str(format!("{key} {language}"));
    noted.is_some_and(|noted| noted.with_dict(|noted| noted.get(&place).is_some()))
}

/// `template_key(env, template)`: the key that a template is compiled under, if
/// the database has it as it was when it was compiled.
pub(crate) fn template_key(store: &Store, _: &Ctx, args: Args) -> R {
    let [Value::Env(env), template] = &*args.pos else {
        return Err(Exc::type_error(
            "template_key() takes an environment and a key",
        ));
    };
    let key = format::str(template);
    // Whether nobody else has a say in a document is looked at where one is
    // asked for.
    match store.noted(ASKED, 0) {
        Some(Value::None) => {}
        Some(why) => return Err(Exc::not_lowered(format::str(&why))),
        None => {
            return Err(Exc::not_lowered(format!("the template {key} in an action")));
        }
    }
    if !known().any(|[of, ..]| *of == *key) {
        return Err(Exc::not_lowered(format!("the template {key}")));
    }
    let asked = env.context.get(&Value::str("lang"));
    let asked = asked.filter(|lang| lang.truthy()).map(format::str);
    let language = asked.as_deref().unwrap_or("en_US");
    let sum_in = |language: &str| {
        let has = |languages: &str| languages.split(',').any(|known| known == language);
        let mut of_key = known().filter(|[of, languages, _]| *of == &*key && has(languages));
        of_key.next().map(|[.., sum]| Value::str(sum))
    };
    let Some(sum) = sum_in(language) else {
        return Err(Exc::not_lowered(format!(
            "the template {key} in {language}"
        )));
    };
    // By language, since a document may be in two.
    let mut by_language = match store.noted(NOTE, 0) {
        Some(Value::Dict(noted)) => noted.borrow().clone(),
        _ => Dict::default(),
    };
    let sums = match by_language.get(&Value::str(language)).cloned() {
        Some(sums) => sums,
        None => {
            let keys: BTreeSet<_> = known().map(|[key, ..]| key).collect();
            let keys = keys.into_iter().map(Value::str).collect();
            let given = Value::list(vec![Value::list(keys), Value::str(language)]);
            let mut sums = Dict::default();
            for row in store.ask(SUMS, &given)? {
                if let [key, sum] = &*row {
                    sums.insert(key.clone(), sum.clone())?;
                }
            }
            let sums = Value::dict(sums);
            by_language.insert(Value::str(language), sums.clone())?;
            store.note(NOTE, 0, Value::dict(by_language));
            sums
        }
    };
    let now = sums.with_dict(|sums| sums.get(template).cloned());
    let is_now = |sum: &Value| now.as_ref().is_some_and(|now| now.py_eq(sum));
    if !is_now(&sum) {
        // A language can be active without its translations, and then Odoo's
        // text is the English one.
        if sum_in("en_US").is_some_and(|english| is_now(&english)) {
            let mut all = match store.noted(IN_ENGLISH, 0) {
                Some(Value::Dict(noted)) => noted.borrow().clone(),
                _ => Dict::default(),
            };
            all.insert(Value::str(format!("{key} {language}")), Value::Bool(true))?;
            store.note(IN_ENGLISH, 0, Value::dict(all));
            return Ok(Value::str(&*key));
        }
        return Err(Exc::not_lowered(format!(
            "the template {key}, which is another one in this database"
        )));
    }
    Ok(Value::str(&*key))
}
