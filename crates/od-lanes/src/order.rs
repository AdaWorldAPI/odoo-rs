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
    /// By the bytes: texts under collation `C`, and times.
    Bytes,
    /// `numeric`.
    Decimal,
    /// `double precision` and `real`.
    Float,
    /// Equal or not, and no more: `jsonb`, and texts under another collation.
    None,
}

impl Order {
    /// The order of the values of the SQL type `ty`; `bytewise` says that the
    /// database orders texts by their bytes.
    #[must_use]
    pub fn of(ty: &str, bytewise: bool) -> Self {
        match ty.split('(').next().unwrap_or(ty) {
            "numeric" => Order::Decimal,
            "double precision" | "real" => Order::Float,
            "text" | "character varying" if bytewise => Order::Bytes,
            // `2024-01-31 10:00:00.5`. An end that is missing is less, as here.
            "timestamp" | "timestamp without time zone" | "date" => Order::Bytes,
            _ => Order::None,
        }
    }

    /// `None` when the two do not compare, or one is no value of the type.
    #[must_use]
    pub fn compare(self, a: &str, b: &str) -> Option<Ordering> {
        match self {
            Order::Bytes => Some(a.as_bytes().cmp(b.as_bytes())),
            Order::Decimal | Order::Float if special(a) != 0 || special(b) != 0 => {
                // It is no number, or it is beyond all: that alone decides.
                let is_value = |text| special(text) != 0 || self.compare(text, "0").is_some();
                (is_value(a) && is_value(b)).then(|| special(a).cmp(&special(b)))
            }
            Order::Decimal => Some(decimal(a)?.compare(&decimal(b)?)),
            Order::Float => a.parse::<f64>().ok()?.partial_cmp(&b.parse().ok()?),
            Order::None => (a == b).then_some(Ordering::Equal),
        }
    }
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
        assert_eq!(Order::Bytes.compare(a, b), Some(Ordering::Less));
    }

    #[test]
    fn texts_have_an_order_only_where_the_database_goes_by_bytes() {
        assert_eq!(Order::of("character varying(8)", true), Order::Bytes);
        assert_eq!(Order::of("character varying(8)", false), Order::None);
        assert_eq!(Order::of("numeric(12,6)", false), Order::Decimal);
        assert_eq!(Order::of("jsonb", true), Order::None);
        assert_eq!(Order::None.compare("a", "b"), None);
    }
}
