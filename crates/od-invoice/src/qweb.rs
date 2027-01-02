//! The templates of a move's document and of its mails. Odoo makes Python of a template, and that
//! is compiled here (`harvest/qweb`). A database can have changed a template or
//! an addon can add to it, so each is compared with what was compiled first.

use std::collections::BTreeSet;

use md5::{Digest, Md5};
use od_orm::Store;
use ruff_python_polyfill::{format, Args, Ctx, Dict, Env, Exc, Records, Value, R};

/// Each template by its key: languages and the sum of its views in them.
const KNOWN: &str = include_str!("../../../harvest/qweb/templates.tsv");
/// How the sums are made, as the exporter does.
const SUMS: &str = include_str!("../../../scripts/oracle/templates.sql");
/// Whether a bundle of files has styles and scripts.
const BUNDLES: &str = include_str!("../../../harvest/qweb/bundles.tsv");
/// Noted of a store that is asked for something by name, which no action is: why
/// it can make no document, or `None`.
pub(crate) const ASKED: &str = "asked by name";
/// Noted of a store: why it makes no receipt of a payment, or nothing.
pub(crate) const RECEIPTS: &str = "receipts";
const NOTE: &str = "templates";
/// Noted of a store: the templates that a database has in another language than
/// it is asked for, as English for one that it has no translation of. Each is
/// its key and the language that is asked for, with the one that it is in.
const IN_ANOTHER: &str = "templates in another language";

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
    // A text that is another one elsewhere in the template has a number.
    let of = key.split_once('#').map_or(&**key, |(of, _)| of);
    let place = place(of, language);
    let noted = store.noted(IN_ANOTHER, 0);
    let noted = noted.and_then(|noted| noted.with_dict(|noted| noted.get(&place).cloned()));
    let said = match noted.as_ref().unwrap_or(language) {
        Value::Str(language) => crate::i18n::text(key, language, term),
        _ => None,
    };
    Ok(said.map_or_else(|| text.clone(), Value::str))
}

fn place(key: &str, asked: &Value) -> Value {
    Value::str(format!("{key} {}", format::str(asked)))
}

/// Note that a template is in `language`, though it is asked for in `asked`.
fn in_another(store: &Store, key: &str, asked: &Value, language: &str) -> R<()> {
    let mut all = match store.noted(IN_ANOTHER, 0) {
        Some(Value::Dict(noted)) => noted.borrow().clone(),
        _ => Dict::default(),
    };
    all.insert(place(key, asked), Value::str(language))?;
    store.note(IN_ANOTHER, 0, Value::dict(all));
    Ok(())
}

/// The template that is the text of a mail: its key and a language that says so.
fn of_mail(text: &str) -> Option<(&'static str, &'static str)> {
    let sum = format!("{:x}", Md5::digest(text));
    let [key, languages, _] = known().find(|[.., of]| *of == sum)?;
    Some((key, languages.split(',').next()?))
}

/// `lxml.html.fragment_fromstring(text, create_parent='div')`: Odoo reads the text
/// of a mail for what makes Python of it. That is made already, by the text.
pub(crate) fn fragment(_: &Store, _: &Ctx, args: Args) -> R {
    match (&*args.pos, &*args.kw) {
        ([text @ (Value::Str(_) | Value::Markup(_))], [(name, Value::Str(parent))])
            if &**name == "create_parent" && &**parent == "div" =>
        {
            Ok(text.clone())
        }
        _ => Err(Exc::not_lowered("this HTML for lxml")),
    }
}

/// Whether a template may only have what is allowed to everybody for a model.
fn for_a_model(env: &Env) -> bool {
    let for_model = Value::str("raise_on_forbidden_code_for_model");
    env.context.get(&for_model).is_some_and(Value::truthy)
}

fn not_allowed() -> Exc {
    let why = "This directive is not allowed for this rendering mode.";
    Exc::new("PermissionError", why)
}

/// `ir.qweb._generate_code(template)`, which is asked whether a mail has what only
/// an editor of templates may write. Each that is known has, says who exports them.
pub(crate) fn forbidden(_: &Store, _: &Ctx, qweb: &Records, args: Args) -> R {
    match args.pos.first() {
        Some(Value::Str(text) | Value::Markup(text))
            if for_a_model(&qweb.env) && of_mail(text).is_some() =>
        {
            Err(not_allowed())
        }
        _ => Err(Exc::not_lowered("a mail with a text of its own")),
    }
}

/// The keys that a template is compiled under: its own, and `<key>@<addon>` for
/// what it is where an addon is installed.
fn variants(key: &str) -> BTreeSet<&'static str> {
    let of = known().map(|[of, ..]| of);
    of.filter(|of| of.split('@').next() == Some(key)).collect()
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
    if key.starts_with("account.report_payment_receipt") {
        match store.noted(RECEIPTS, 0) {
            None | Some(Value::None) => {}
            Some(why) => return Err(Exc::not_lowered(format::str(&why))),
        }
    }
    let asked = env.context.get(&Value::str("lang"));
    if key.contains('<') {
        let Some((of, language)) = of_mail(&key) else {
            return Err(Exc::not_lowered("a mail with a text of its own"));
        };
        if for_a_model(env) {
            return Err(not_allowed());
        }
        in_another(store, of, asked.unwrap_or(&Value::None), language)?;
        return Ok(Value::str(of));
    }
    let variants = variants(&key);
    if variants.is_empty() {
        return Err(Exc::not_lowered(format!("the template {key}")));
    }
    let asked = asked.filter(|lang| lang.truthy()).map(format::str);
    let language = asked.as_deref().unwrap_or("en_US");
    let sums_in = |language: &str| {
        let has = |languages: &str| languages.split(',').any(|known| known == language);
        let of_key = known().filter(|[of, languages, _]| variants.contains(of) && has(languages));
        let of_key = of_key.map(|[of, _, sum]| (of, Value::str(sum)));
        of_key.collect::<Vec<_>>()
    };
    let known_sums = sums_in(language);
    if known_sums.is_empty() {
        return Err(Exc::not_lowered(format!(
            "the template {key} in {language}"
        )));
    }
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
    let now = |sums: Vec<(&'static str, Value)>| {
        let mut same = sums
            .into_iter()
            .filter(|(_, sum)| now.as_ref().is_some_and(|now| now.py_eq(sum)));
        same.next().map(|(of, _)| of)
    };
    if let Some(of) = now(known_sums) {
        return Ok(Value::str(of));
    }
    // A language can be active without its translations, and then Odoo's text is
    // the English one.
    if let Some(of) = now(sums_in("en_US")) {
        in_another(store, of, &Value::str(language), "en_US")?;
        return Ok(Value::str(of));
    }
    Err(Exc::not_lowered(format!(
        "the template {key}, which is another one in this database"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INVOICE: &str = "account.email_template_edi_invoice";

    fn said(store: &Store, key: &str, language: Value, text: &str) -> String {
        let ctx = Ctx::new(store.host(), &[], 12);
        let args = Args::new().pos(Value::str(key)).pos(language);
        let said = template_text(store, &ctx, args.pos(Value::str(text))).unwrap();
        format::str(&said)
    }

    /// The text of a mail decides which language it is in, not who asks for it: a
    /// field without a translation has the English one.
    #[test]
    fn a_mail_is_in_the_language_of_its_text() {
        let store = Store::new(od_orm::Setup::default());
        let paid = "\n            This invoice is already paid.";
        let german = "\n            Diese Rechnung wurde bereits beglichen.";
        let asked = || Value::str("de_DE");
        assert_eq!(said(&store, INVOICE, asked(), paid), german);
        in_another(&store, INVOICE, &asked(), "en_US").unwrap();
        assert_eq!(said(&store, INVOICE, asked(), paid), paid);
        // Who has no language can have been given a German text.
        in_another(&store, INVOICE, &Value::None, "de_DE").unwrap();
        assert_eq!(said(&store, INVOICE, Value::None, paid), german);
    }

    /// A text that a language has another word for in another place.
    #[test]
    fn a_text_is_told_by_its_place() {
        let store = Store::new(od_orm::Setup::default());
        let chinese = || Value::str("zh_CN");
        let second = format!("{INVOICE}#1");
        assert_eq!(said(&store, &second, chinese(), ","), "，");
        assert_eq!(said(&store, INVOICE, chinese(), ","), " 公司，");
        // What is noted of the template holds in each place.
        in_another(&store, INVOICE, &chinese(), "en_US").unwrap();
        assert_eq!(said(&store, &second, chinese(), ","), ",");
    }

    /// A mail that somebody has written is another one than any that is compiled.
    #[test]
    fn a_mail_with_a_text_of_its_own_is_refused() {
        assert_eq!(of_mail("<p>Dear <t t-out=\"object.name\"/></p>"), None);
        let store = Store::new(od_orm::Setup::default());
        let ctx = Ctx::new(store.host(), &[], 12);
        let text = || Value::str("<p>x</p>");
        let whole = Args::new().pos(text());
        assert!(fragment(&store, &ctx, whole.kw("create_parent", Value::str("div"))).is_ok());
        assert!(fragment(&store, &ctx, Args::new().pos(text())).is_err());
    }
}
