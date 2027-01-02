//! What Odoo's mail tools ask of Python's libraries: `html` and `idna`,
//! and what makes a message's identifier.

use od_orm::Store;
use ruff_python_polyfill::{Args, Ctx, Exc, Value, R};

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
    fn plain_references_are_read_and_others_are_not() {
        assert_eq!(
            unescaped("a &amp;&lt; &#39;b&nbsp;& c &").as_deref(),
            Some("a &< 'b\u{a0}& c &")
        );
        assert_eq!(unescaped("&eacute;"), None);
        assert_eq!(unescaped("&amp"), None);
        assert_eq!(unescaped("&#233;"), None);
    }
}
