//! The inalterability hash chain of `account.move._calculate_hashes`
//! (hash version 4), byte for byte.
//!
//! Nothing here knows about a database or about `account.move`: a record is a
//! map of field name to already-stringified value, so another ledger can chain
//! its own documents through [`Chain`].

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The hash version Odoo 19 writes (`MAX_HASH_VERSION`).
pub const HASH_VERSION: u8 = 4;

/// The canonical form of one document: field name to Python-`str` value.
pub type Record = BTreeMap<String, String>;

/// Odoo's `float_repr`: fixed digits, and never a negative zero.
#[must_use]
pub fn float_repr(value: f64, digits: usize) -> String {
    let s = format!("{value:.digits$}");
    // `float_is_zero` replaces a value that rounds to zero by 0.0, which
    // drops the sign that the formatter would keep.
    match s.strip_prefix('-') {
        Some(abs) if abs.bytes().all(|b| b == b'0' || b == b'.') => abs.to_string(),
        _ => s,
    }
}

/// `json.dumps(record, sort_keys=True, ensure_ascii=True, separators=(',', ':'))`.
#[must_use]
pub fn canonical_json(record: &Record) -> String {
    let mut out = String::from("{");
    for (i, (key, value)) in record.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_json_string(&mut out, key);
        out.push(':');
        push_json_string(&mut out, value);
    }
    out.push('}');
    out
}

fn push_json_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            ' '..='~' => out.push(c),
            // Python escapes everything else as UTF-16 code units.
            _ => {
                for unit in c.encode_utf16(&mut [0; 2]) {
                    let _ = write!(out, "\\u{unit:04x}");
                }
            }
        }
    }
    out.push('"');
}

/// A hash chain, positioned after its last hashed document.
#[derive(Debug, Clone, Default)]
pub struct Chain {
    previous: String,
}

impl Chain {
    /// Continues after `previous`, the stored hash of the last document
    /// (`None` for the first document of a chain).
    #[must_use]
    pub fn after(previous: Option<&str>) -> Self {
        let previous = previous.unwrap_or_default();
        // The version prefix (`$4$`) is not part of the chained value.
        let bare = match previous.strip_prefix('$') {
            Some(rest) => rest.split('$').nth(1).unwrap_or_default(),
            None => previous,
        };
        Self {
            previous: bare.to_string(),
        }
    }

    /// Hashes the next document and advances. Returns the stored form,
    /// `$4$<hex>`.
    pub fn push(&mut self, record: &Record) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.previous.as_bytes());
        hasher.update(canonical_json(record).as_bytes());
        let mut hex = String::with_capacity(64);
        for byte in hasher.finalize() {
            let _ = write!(hex, "{byte:02x}");
        }
        self.previous.clone_from(&hex);
        format!("${HASH_VERSION}${hex}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_matches_python_dumps() {
        let record: Record = [
            ("b", "a\"b\\c\n\t\u{8}\u{c}\r\u{1}\u{7f}"),
            ("a", "Gebühr 😀"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        // Written by CPython 3.12 for the same mapping.
        assert_eq!(
            canonical_json(&record),
            r#"{"a":"Geb\u00fchr \ud83d\ude00","b":"a\"b\\c\n\t\b\f\r\u0001\u007f"}"#
        );
    }

    #[test]
    fn float_repr_drops_the_sign_of_zero_only() {
        assert_eq!(float_repr(-0.001, 2), "0.00");
        assert_eq!(float_repr(-0.0, 2), "0.00");
        assert_eq!(float_repr(-0.01, 2), "-0.01");
        assert_eq!(float_repr(1_234_567.89, 2), "1234567.89");
        assert_eq!(float_repr(-0.4, 0), "0");
        assert_eq!(float_repr(1500.0, 0), "1500");
    }

    #[test]
    fn the_version_prefix_is_not_chained() {
        let record: Record = [("k".to_string(), "v".to_string())].into();
        let first = Chain::after(None).push(&record);
        let bare = first.rsplit('$').next().expect("hash");
        let from_stored = Chain::after(Some(&first)).push(&record);
        assert_eq!(from_stored, Chain::after(Some(bare)).push(&record));
        assert_ne!(from_stored, first, "the predecessor changes the hash");
    }
}
