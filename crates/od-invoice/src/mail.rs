//! What Odoo's mail tools ask of Python's libraries: `email.utils` and `idna`,
//! and what makes a message's identifier.

use od_orm::Store;
use ruff_python_polyfill::{iter, Args, Ctx, Exc, Value, R};

/// The characters that RFC 5322 gives a meaning in an address.
const SPECIAL: &str = "()<>@,;:\\\".[]";

/// One address as `email.utils.getaddresses` reads it, when it is written in
/// one of the plain ways: `local@domain`, `<local@domain>`, `Name
/// <local@domain>` and `"Name" <local@domain>`. Comments, escapes, groups and
/// routes are read by rules that are not here.
fn address(text: &str) -> Option<(String, String)> {
    let plain = |address: &str| {
        let odd = |c: char| c.is_whitespace() || (SPECIAL.contains(c) && !"@.".contains(c));
        // With something on both sides of one `@`: what has no domain is read
        // by rules that are not here.
        let whole = address.split_once('@').is_none_or(|(local, domain)| {
            !local.is_empty() && !domain.is_empty() && !domain.contains('@')
        });
        (!address.is_empty() && whole && !address.contains(odd)).then(|| address.to_owned())
    };
    let text = text.trim();
    let Some((name, rest)) = text.split_once('<') else {
        return plain(text).map(|address| (String::new(), address));
    };
    let address = plain(rest.strip_suffix('>')?)?;
    let name = name.trim();
    let name = match name.strip_prefix('"') {
        // What is quoted stays as it is, blanks and all.
        Some(quoted) => {
            let quoted = quoted.strip_suffix('"')?;
            (!quoted.contains(['"', '\\']))
                .then_some(quoted)?
                .to_owned()
        }
        // Words of a name that is not quoted are a blank apart.
        None => {
            let name = (!name.contains(|c| SPECIAL.contains(c))).then_some(name)?;
            name.split_whitespace().collect::<Vec<_>>().join(" ")
        }
    };
    Some((name, address))
}

/// `email.utils.getaddresses(texts)`.
pub(crate) fn addresses(_: &Store, _: &Ctx, args: Args) -> R {
    let [texts] = &*args.pos else {
        return Err(Exc::type_error("getaddresses() takes a list of texts"));
    };
    let mut all = Vec::new();
    for text in iter(texts)?.collect()? {
        let Value::Str(text) = &text else {
            return Err(Exc::type_error("getaddresses() takes a list of texts"));
        };
        if text.contains(['"', '(']) && text.contains(',') {
            // A comma within a name or a comment is no end of an address.
            return Err(Exc::not_lowered("addresses with quotes and commas"));
        }
        for one in text.split(',').filter(|one| !one.trim().is_empty()) {
            let (name, address) =
                address(one).ok_or_else(|| Exc::not_lowered("an address written this way"))?;
            all.push(Value::tuple(vec![Value::str(name), Value::str(address)]));
        }
    }
    Ok(Value::list(all))
}

/// `html2plaintext(html)`, for what [`crate::said::plain`] knows the text of.
pub(crate) fn plain_text(_: &Store, _: &Ctx, args: Args) -> R {
    let known = match args.pos.first() {
        Some(Value::None | Value::Bool(false)) => Some(String::new()),
        Some(Value::Str(html) | Value::Markup(html)) => crate::said::plain(html),
        _ => None,
    };
    let known = known.ok_or_else(|| Exc::not_lowered("the text of this HTML"))?;
    Ok(Value::str(known))
}

/// The references that `html.unescape` is asked to read here, of the 2231
/// that HTML names.
const NAMED: [(&str, &str); 7] = [
    ("&amp;", "&"),
    ("&lt;", "<"),
    ("&gt;", ">"),
    ("&quot;", "\""),
    ("&#39;", "'"),
    ("&#34;", "\""),
    ("&nbsp;", "\u{a0}"),
];

/// A text without its character references, when it has none but [`NAMED`].
fn unescaped(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match NAMED.iter().find(|(name, _)| rest.starts_with(name)) {
            Some((name, of)) => {
                out.push_str(of);
                rest = &rest[name.len()..];
            }
            // Another reference, with or without its semicolon.
            None if rest[1..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '#') => {
                return None;
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    Some(out)
}

/// `html.unescape(text)`.
pub(crate) fn unescape(_: &Store, _: &Ctx, args: Args) -> R {
    let [Value::Str(text) | Value::Markup(text)] = &*args.pos else {
        return Err(Exc::type_error("unescape() takes a text"));
    };
    let read = unescaped(text).ok_or_else(|| Exc::not_lowered("a character reference"))?;
    Ok(Value::str(read))
}

/// `idna.encode(domain)`, which Odoo asks only for a domain that is not ASCII.
pub(crate) fn idna(_: &Store, _: &Ctx, _: Args) -> R {
    Err(Exc::not_lowered("a domain that is not ASCII"))
}

/// `generate_tracking_message_id(res_id)`: a text that no other message has,
/// of a random number, the time and the name of the machine, as Odoo's is. The
/// database gives the number and the time, so that a run that is recorded has
/// them in what it asked.
pub(crate) fn message_id(store: &Store, _: &Ctx, args: Args) -> R {
    let [of] = &*args.pos else {
        return Err(Exc::type_error(
            "generate_tracking_message_id() takes one argument",
        ));
    };
    let of = ruff_python_polyfill::format::str(of);
    let sql = "SELECT lpad(floor(random() * 1e15)::bigint::text, 15, '0'), \
               to_char(extract(epoch FROM clock_timestamp()), 'FM9999999999.000000000000000')";
    let rows = store.ask(sql, &Value::list(Vec::new()))?;
    let (random, seconds) = match rows.first().map(Vec::as_slice) {
        Some([Value::Str(random), Value::Str(seconds)]) => (random.clone(), seconds.clone()),
        _ => return Err(Exc::not_lowered("a random number and the time")),
    };
    let host = std::env::var("HOSTNAME").unwrap_or_else(|_| "localhost".to_owned());
    Ok(Value::str(format!(
        "<{random}.{seconds}-openerp-{of}@{host}>"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_addresses_are_read_and_others_are_not() {
        let read = |text| address(text).map(|(n, a)| format!("{n}|{a}"));
        assert_eq!(read("a@b.c").as_deref(), Some("|a@b.c"));
        assert_eq!(read(" <a@b.c> ").as_deref(), Some("|a@b.c"));
        assert_eq!(
            read("\"Odoo  Bot\" <a@b.c>").as_deref(),
            Some("Odoo  Bot|a@b.c")
        );
        assert_eq!(read("Odoo  Bot <a@b.c>").as_deref(), Some("Odoo Bot|a@b.c"));
        assert_eq!(read("a@"), None);
        assert_eq!(read("Name <a@>"), None);
        assert_eq!(read("@b.c"), None);
        assert_eq!(
            unescaped("a &amp;&lt; &#39;b&nbsp;& c &").as_deref(),
            Some("a &< 'b\u{a0}& c &")
        );
        assert_eq!(unescaped("&eacute;"), None);
        assert_eq!(unescaped("&amp"), None);
        assert_eq!(unescaped("&#233;"), None);
        for other in [
            "a b@c.d",
            "\"a\\\"b\" <a@b.c>",
            "a (b) <a@b.c>",
            "<a@b.c",
            "x: a@b.c;",
        ] {
            assert_eq!(read(other), None, "{other}");
        }
    }
}
