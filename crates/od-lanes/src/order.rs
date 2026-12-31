//! How two values of a column compare, for those that are held as codes.
//!
//! A code says which text it is and nothing about its order. PostgreSQL orders
//! values, and calls `1.0` and `1.00` equal. So a comparison is made with each
//! text of the codebook once, and the codes for which it holds are looked for
//! in the lane.

use std::cmp::Ordering;

/// The order of a column's type, over the texts PostgreSQL prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// By the bytes: texts under collation `C`.
    Bytes,
    /// Dates and times, by the bytes too, as long as they are written as PostgreSQL
    /// prints them and of the years that have four digits.
    Time,
    /// `numeric`.
    Decimal,
    /// `double precision` and `real`.
    Float,
    /// `jsonb`: equal or not, and no more.
    Json,
    /// Equal or not, and no more: texts under another collation.
    None,
    /// Not even that: a type without `=`, or a collation under which different
    /// texts are equal.
    Unknown,
}

/// What the collation of a column does with its texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Texts {
    /// It orders them by their bytes.
    Bytes,
    /// Those that are equal have the same bytes, and that is all.
    Distinct,
    /// Texts of different bytes can be equal.
    Unknown,
}

impl Texts {
    /// By the name of the collation at the C library, `unknown` for one that is
    /// not deterministic, and anything else for one of another provider.
    #[must_use]
    pub fn of(collation: &str) -> Self {
        match collation {
            "C" | "POSIX" | "C.UTF-8" | "C.utf8" => Texts::Bytes,
            "unknown" => Texts::Unknown,
            _ => Texts::Distinct,
        }
    }
}

impl Order {
    /// The order of the values of the SQL type `ty` under a collation.
    #[must_use]
    pub fn of(ty: &str, texts: Texts) -> Self {
        match ty.split('(').next().unwrap_or(ty) {
            "numeric" => Order::Decimal,
            "double precision" | "real" => Order::Float,
            "text" | "character varying" => match texts {
                Texts::Bytes => Order::Bytes,
                Texts::Distinct => Order::None,
                Texts::Unknown => Order::Unknown,
            },
            "jsonb" => Order::Json,
            // As they are printed, equal ones are the same text.
            "boolean" | "smallint" | "integer" | "bigint" | "bytea" | "uuid" => Order::None,
            // `2024-01-31 10:00:00.5`. An end that is missing is less, as here.
            "timestamp" | "timestamp without time zone" | "date" => Order::Time,
            _ => Order::Unknown,
        }
    }

    /// Whether its values are less or more than others.
    pub(crate) fn is_ordered(self) -> bool {
        !matches!(self, Order::Json | Order::None | Order::Unknown)
    }

    /// The order that a statement sorts values of the SQL type `ty` in, where that is
    /// known: whole numbers have one too, and `false` is before `true`.
    pub(crate) fn sorts(self, ty: &str) -> Option<Self> {
        match ty {
            "smallint" | "integer" | "bigint" => Some(Order::Decimal),
            // Printed as `f` and `t`.
            "boolean" => Some(Order::Bytes),
            _ => self.is_ordered().then_some(self),
        }
    }

    /// `None` when the two do not compare, or one is no value of the type.
    #[must_use]
    pub fn compare(self, a: &str, b: &str) -> Option<Ordering> {
        match self {
            Order::Bytes => Some(a.as_bytes().cmp(b.as_bytes())),
            Order::Time => (is_printed(a) && is_printed(b)).then(|| a.as_bytes().cmp(b.as_bytes())),
            Order::Decimal | Order::Float if special(a) != 0 || special(b) != 0 => {
                // It is no number, or it is beyond all: that alone decides.
                let is_value = |text| special(text) != 0 || self.compare(text, "0").is_some();
                (is_value(a) && is_value(b)).then(|| special(a).cmp(&special(b)))
            }
            Order::Decimal => Some(decimal(a)?.compare(&decimal(b)?)),
            Order::Float => a.parse::<f64>().ok()?.partial_cmp(&b.parse().ok()?),
            Order::Json => (json(a) == json(b)).then_some(Ordering::Equal),
            Order::None => (a == b).then_some(Ordering::Equal),
            Order::Unknown => None,
        }
    }
}

/// Whether a date or a time is written as PostgreSQL prints it, so that equal ones are
/// the same text: `2024-01-31`, `2024-01-31 10:00:00`, `2024-01-31 10:00:00.5`.
fn is_printed(text: &str) -> bool {
    let (whole, part) = match text.split_once('.') {
        Some((whole, part)) => (whole, Some(part)),
        None => (text, None),
    };
    let form = b"0000-00-00 00:00:00";
    let is = |(c, form): (u8, &u8)| match form {
        b'0' => c.is_ascii_digit(),
        form => c == *form,
    };
    let fits = whole.bytes().zip(form).all(is);
    let is_part = |part: &str| {
        let digits = part.bytes().all(|c| c.is_ascii_digit());
        digits && !part.is_empty() && !part.ends_with('0')
    };
    fits && match part {
        Some(part) => whole.len() == 19 && is_part(part),
        None => matches!(whole.len(), 10 | 19),
    }
}

/// A `jsonb` with its numbers without the zeros that say nothing. PostgreSQL
/// prints all else of equal ones alike, the keys in one order.
fn json(text: &str) -> String {
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(c) = rest.chars().next() {
        let is_number = |c: char| c.is_ascii_digit() || matches!(c, '-' | '.');
        let len = if c == '"' {
            let mut escaped = false;
            let end = rest[1..].find(|c| {
                let ends = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                ends
            });
            end.map_or(rest.len(), |end| end + 2)
        } else if is_number(c) {
            rest.find(|c| !is_number(c)).unwrap_or(rest.len())
        } else {
            c.len_utf8()
        };
        let (token, after) = rest.split_at(len);
        match decimal(token).filter(|_| is_number(c)) {
            Some(Decimal {
                negative,
                whole,
                fraction,
            }) => {
                out.push_str(if negative { "-" } else { "" });
                out.extend([whole, ".", fraction]);
            }
            None => out.push_str(token),
        }
        rest = after;
    }
    out
}

/// Where PostgreSQL has the values that are no number, of all others: `NaN` is
/// equal to itself and more than the rest.
fn special(text: &str) -> i8 {
    match text {
        "-Infinity" => -1,
        "Infinity" => 1,
        "NaN" => 2,
        _ => 0,
    }
}

/// The digits of a `numeric`, without the zeros that say nothing.
#[derive(Debug, PartialEq, Eq)]
struct Decimal<'a> {
    negative: bool,
    whole: &'a str,
    fraction: &'a str,
}

fn decimal(text: &str) -> Option<Decimal<'_>> {
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let all_digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    if digits.len() - usize::from(digits.contains('.')) == 0
        || !all_digits(whole)
        || !all_digits(fraction)
    {
        return None;
    }
    let whole = whole.trim_start_matches('0');
    let fraction = fraction.trim_end_matches('0');
    Some(Decimal {
        negative: negative && !(whole.is_empty() && fraction.is_empty()),
        whole,
        fraction,
    })
}

impl Decimal<'_> {
    fn compare(&self, other: &Self) -> Ordering {
        let size = |d: &Self| (d.whole.len(), d.whole.to_owned(), d.fraction.to_owned());
        match (self.negative, other.negative) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => size(self).cmp(&size(other)),
            (true, true) => size(other).cmp(&size(self)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numerics_compare_by_value() {
        let sorted = ["-10", "-9.5", "-0.01", "0", "0.001", "0.01", "9.99", "10"];
        for (i, a) in sorted.iter().enumerate() {
            for (j, b) in sorted.iter().enumerate() {
                assert_eq!(Order::Decimal.compare(a, b), Some(i.cmp(&j)), "{a} {b}");
            }
        }
        for (a, b) in [("1", "1.00"), ("-0.00", "0"), ("007.10", "7.1")] {
            assert_eq!(Order::Decimal.compare(a, b), Some(Ordering::Equal));
        }
        for text in ["", "-", ".", "1e3", "nan", "1.2.3"] {
            assert_eq!(Order::Decimal.compare(text, text), None, "{text}");
        }
    }

    #[test]
    fn what_is_no_number_has_a_place_too() {
        let sorted = ["-Infinity", "-1", "0", "2", "Infinity", "NaN"];
        for order in [Order::Decimal, Order::Float] {
            for (i, a) in sorted.iter().enumerate() {
                for (j, b) in sorted.iter().enumerate() {
                    assert_eq!(order.compare(a, b), Some(i.cmp(&j)), "{a} {b}");
                }
            }
            assert_eq!(order.compare("NaN", "ten"), None);
        }
    }

    #[test]
    fn a_time_without_a_fraction_is_before_one_with() {
        let (a, b) = ("2024-01-31 10:00:00", "2024-01-31 10:00:00.5");
        assert_eq!(Order::Time.compare(a, b), Some(Ordering::Less));
    }

    /// PostgreSQL says that some of these are equal, and their bytes do not.
    #[test]
    fn a_time_that_is_written_otherwise_does_not_compare() {
        for text in [
            "2024-01-31 10:00:00.0",
            "2024-01-31 10:00:00.50",
            "2024-01-31 10:00:00.",
            "2024-01-31T10:00:00",
            "2024-01-31 10:00",
            "2024-1-31",
            "10000-01-31",
            "0044-03-15 BC",
            "2024-01-31.5",
            "infinity",
            "",
        ] {
            assert_eq!(Order::Time.compare(text, text), None, "{text}");
        }
        for text in [
            "2024-01-31",
            "2024-01-31 10:00:00",
            "2024-01-31 10:00:00.000001",
        ] {
            assert_eq!(
                Order::Time.compare(text, text),
                Some(Ordering::Equal),
                "{text}"
            );
        }
    }

    #[test]
    fn a_collation_says_how_texts_compare() {
        let of = |collation| Order::of("character varying(8)", Texts::of(collation));
        assert_eq!(of("C"), Order::Bytes);
        assert_eq!(of("en_US.utf8"), Order::None);
        assert_eq!(of("other"), Order::None);
        assert_eq!(of("unknown"), Order::Unknown);
        assert_eq!(Order::of("numeric(12,6)", Texts::Unknown), Order::Decimal);
        assert_eq!(Order::of("json", Texts::Bytes), Order::Unknown);
        assert_eq!(Order::None.compare("a", "b"), None);
        assert_eq!(Order::Unknown.compare("a", "a"), None);
    }

    #[test]
    fn numbers_in_jsonb_are_equal_by_value() {
        let equal = |a, b| Order::Json.compare(a, b).is_some();
        assert!(equal(r#"{"n": 1.0}"#, r#"{"n": 1.00}"#));
        assert!(equal(r#"[1, -0.50, 0.0]"#, r#"[1.0, -0.5, 0]"#));
        assert!(!equal(r#"{"n": 1.0}"#, r#"{"n": 10}"#));
        assert!(!equal(r#"{"n": -1}"#, r#"{"n": 1}"#));
        // In a text they are no numbers, also after an escaped quote.
        assert!(!equal(r#""1.0""#, r#""1.00""#));
        assert!(!equal(r#"["\" 1.0"]"#, r#"["\" 1.00"]"#));
        assert!(equal(r#"["\\", 1.0]"#, r#"["\\", 1.00]"#));
        assert!(!equal(r#""1""#, "1"));
    }
}
