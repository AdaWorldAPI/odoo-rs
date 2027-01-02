//! What babel knows of a language, as `scripts/oracle/export_locales.py` wrote
//! it down: how a list is joined, and the names in a date.

use std::collections::HashMap;
use std::sync::OnceLock;

use ruff_python_polyfill::{Date, DateTime, Exc, R};

const LOCALES: &str = include_str!("../../../harvest/locales.tsv");

type Known = HashMap<&'static str, HashMap<&'static str, String>>;

fn known() -> &'static Known {
    static KNOWN: OnceLock<Known> = OnceLock::new();
    KNOWN.get_or_init(|| {
        let mut all = Known::new();
        let rows = LOCALES.lines().filter(|line| !line.starts_with('#'));
        for row in rows.skip(1) {
            let mut cells = row.split('\t');
            let (Some(language), Some(what), Some(text)) =
                (cells.next(), cells.next(), cells.next())
            else {
                continue;
            };
            if let Ok(text) = serde_json::from_str::<String>(text) {
                all.entry(language).or_default().insert(what, text);
            }
        }
        all
    })
}

/// Whether babel has the language.
pub(crate) fn has(language: &str) -> bool {
    known().contains_key(language)
}

fn text(language: &str, what: &str) -> R<&'static str> {
    let of = known().get(language).and_then(|of| of.get(what));
    of.map(String::as_str)
        .ok_or_else(|| Exc::not_lowered(format!("{what} in {language}")))
}

/// `babel.lists.format_list(items, style, locale)`. A style that the language
/// has not is a `KeyError`, as babel's.
pub(crate) fn list(items: &[String], style: &str, language: &str) -> R<String> {
    let part = |part: &str| {
        let of = known().get(language);
        let pattern = of.and_then(|of| of.get(&*format!("list.{style}.{part}")));
        pattern.ok_or_else(|| Exc::new("KeyError", format!("'{style}'")))
    };
    // The pattern is read once: what an item has in braces is its own.
    let join = |pattern: &str, one: &str, other: &str| {
        let mut out = String::new();
        let mut rest = pattern;
        while let Some(at) = rest.find(['{']) {
            out.push_str(&rest[..at]);
            rest = &rest[at..];
            if let Some(after) = rest.strip_prefix("{0}") {
                out.push_str(one);
                rest = after;
            } else if let Some(after) = rest.strip_prefix("{1}") {
                out.push_str(other);
                rest = after;
            } else {
                out.push('{');
                rest = &rest[1..];
            }
        }
        out + rest
    };
    Ok(match items {
        [] => String::new(),
        [one] => one.clone(),
        [one, other] => join(part("2")?, one, other),
        [first, second, middle @ .., last] => {
            let mut all = join(part("start")?, first, second);
            for item in middle {
                all = join(part("middle")?, &all, item);
            }
            join(part("end")?, &all, last)
        }
    })
}

/// Whether the language has the style of lists.
pub(crate) fn has_lists(language: &str, style: &str) -> bool {
    let of = known().get(language);
    of.is_some_and(|of| of.contains_key(&*format!("list.{style}.2")))
}

/// The day of the week, Monday being 0.
fn weekday(year: i64, month: i64, day: i64) -> i64 {
    // Days since 1970-01-01, which was a Thursday.
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468;
    (days + 3).rem_euclid(7)
}

/// `babel.dates.format_date(date, format=pattern, locale=language)` for the
/// fields of a date that a pattern of LDML has: years, months and days.
pub(crate) fn date(date: Date, pattern: &str, language: &str) -> R<String> {
    written(date, None, pattern, language)
}

/// `babel.dates.format_datetime(time, pattern, locale=language)`, as
/// [`date`] with the fields of a time.
pub(crate) fn time(time: &DateTime, pattern: &str, language: &str) -> R<String> {
    let shown = time.to_string();
    let part = |at: usize| shown.get(at..at + 2).and_then(|part| part.parse().ok());
    match (part(11), part(14), part(17)) {
        (Some(hour), Some(minute), Some(second)) => {
            written(time.date, Some((hour, minute, second)), pattern, language)
        }
        _ => Err(Exc::not_lowered(format!("format_datetime() of {shown}"))),
    }
}

/// The hour, the minute and the second.
type Clock = (i64, i64, i64);

fn written(date: Date, clock: Option<Clock>, pattern: &str, language: &str) -> R<String> {
    let iso = date.to_string();
    let number = |part: &str| part.parse::<i64>().map_err(|_| Exc::type_error("a date"));
    let parts: Vec<&str> = iso.splitn(3, '-').collect();
    let [year, month, day] = *parts else {
        return Err(Exc::not_lowered(format!("format_date() of {iso}")));
    };
    let (year, month, day) = (number(year)?, number(month)?, number(day)?);
    let refused =
        |field: &str| Exc::not_lowered(format!("{field} in the format of a date or time"));
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(first) = rest.chars().next() {
        if first == '\'' {
            // A quoted text, in which two quotes are one.
            let mut end = None;
            let mut chars = rest[1..].char_indices().peekable();
            while let Some((at, c)) = chars.next() {
                if c != '\'' {
                    out.push(c);
                } else if chars.peek().is_some_and(|(_, next)| *next == '\'') {
                    out.push('\'');
                    chars.next();
                } else {
                    end = Some(at + 2);
                    break;
                }
            }
            // Two quotes alone are one, too.
            if end == Some(2) {
                out.push('\'');
            }
            rest = &rest[end.ok_or_else(|| refused("an open quote"))?..];
            continue;
        }
        if !first.is_ascii_alphabetic() {
            out.push(first);
            rest = &rest[first.len_utf8()..];
            continue;
        }
        let count = rest.chars().take_while(|c| *c == first).count();
        let field = &rest[..count];
        rest = &rest[count..];
        match (first, count) {
            ('y', 2) => out.push_str(&format!("{:02}", year.rem_euclid(100))),
            ('y', n) => out.push_str(&format!("{year:0n$}")),
            ('M', 1) => out.push_str(&month.to_string()),
            ('M', 2) => out.push_str(&format!("{month:02}")),
            ('M', 3) => out.push_str(text(language, &format!("month.abbreviated.{month}"))?),
            ('M', 4) => out.push_str(text(language, &format!("month.wide.{month}"))?),
            ('d', 1) => out.push_str(&day.to_string()),
            ('d', 2) => out.push_str(&format!("{day:02}")),
            ('E', 1..=3) => {
                let of = weekday(year, month, day);
                out.push_str(text(language, &format!("day.abbreviated.{of}"))?);
            }
            ('E', 4) => {
                let of = weekday(year, month, day);
                out.push_str(text(language, &format!("day.wide.{of}"))?);
            }
            (_, 1 | 2) if let Some((hour, minute, second)) = clock => {
                let twelve = (hour + 11) % 12 + 1;
                let number = match first {
                    'H' => hour,
                    'h' => twelve,
                    'm' => minute,
                    's' => second,
                    'a' => {
                        let half = if hour < 12 { "am" } else { "pm" };
                        out.push_str(text(language, &format!("period.abbreviated.{half}"))?);
                        continue;
                    }
                    _ => return Err(refused(field)),
                };
                out.push_str(&format!("{number:0count$}"));
            }
            _ => return Err(refused(field)),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(day: &str, pattern: &str, language: &str) -> String {
        date(Date::parse(day).unwrap(), pattern, language).unwrap()
    }

    /// What babel 2.10.3 gives for the same.
    #[test]
    fn a_date_is_written_as_babel_writes_it() {
        assert_eq!(of("2024-03-31", "dd/MM/yyyy", "fr_FR"), "31/03/2024");
        assert_eq!(of("2024-03-05", "d-M-yy", "nl_NL"), "5-3-24");
        assert_eq!(
            of("2024-03-31", "EEEE d MMMM y 'x'", "fr_FR"),
            "dimanche 31 mars 2024 x"
        );
        assert_eq!(
            of("2024-03-31", "EEEE d MMMM y", "de_DE"),
            "Sonntag 31 März 2024"
        );
        assert_eq!(of("1970-01-01", "E, MMM d ''yy", "en_US"), "Thu, Jan 1 '70");
        assert_eq!(
            of("2024-02-29", "'le' d 'o''clock'", "fr_FR"),
            "le 29 o'clock"
        );
        assert!(date(Date::parse("2024-01-01").unwrap(), "HH:mm", "en_US").is_err());
        assert!(date(Date::parse("2024-01-01").unwrap(), "MMMM", "xx_XX").is_err());
    }

    #[test]
    fn a_time_is_written_as_babel_writes_it() {
        let of = |at: &str, pattern: &str, language: &str| {
            time(&DateTime::parse(at).unwrap(), pattern, language).unwrap()
        };
        assert_eq!(
            of("2026-12-24 12:30:00", "dd.MM.yyyy HH:mm:ss", "de_DE"),
            "24.12.2026 12:30:00"
        );
        let clock = "MM/dd/yyyy hh:mm:ss a";
        assert_eq!(
            of("2026-03-04 00:05:09", clock, "en_US"),
            "03/04/2026 12:05:09 AM"
        );
        assert_eq!(
            of("2026-07-01 23:00:01", clock, "am_ET"),
            "07/01/2026 11:00:01 ከሰዓት"
        );
        assert_eq!(
            of("2026-07-01 23:00:01", "h:m:s 'um' H, EEE", "de_DE"),
            "11:0:1 um 23, Mi."
        );
    }

    #[test]
    fn a_list_is_joined_as_the_language_joins_it() {
        let items = |n: usize| {
            ["a", "b", "c", "d"][..n]
                .iter()
                .map(|s| (*s).to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(list(&items(0), "standard", "en_US").unwrap(), "");
        assert_eq!(list(&items(1), "standard", "en_US").unwrap(), "a");
        assert_eq!(list(&items(2), "standard", "en_US").unwrap(), "a and b");
        assert_eq!(
            list(&items(4), "standard", "en_US").unwrap(),
            "a, b, c, and d"
        );
        assert_eq!(
            list(&items(4), "standard", "fr_FR").unwrap(),
            "a, b, c et d"
        );
        assert_eq!(list(&items(3), "or", "nl_NL").unwrap(), "a, b of c");
        assert!(has_lists("fr_FR", "or") && !has_lists("fr_FR", "none"));
        assert_eq!(
            &*list(&items(2), "none", "fr_FR").unwrap_err().kind,
            "KeyError"
        );
        assert!(has("fr_FR") && !has("xx_XX"));
        let braces = ["Invoice {1}".to_owned(), "{0}".to_owned(), "c".to_owned()];
        assert_eq!(
            list(&braces[..2], "standard", "en_US").unwrap(),
            "Invoice {1} and {0}"
        );
        assert_eq!(
            list(&braces, "standard", "en_US").unwrap(),
            "Invoice {1}, {0}, and c"
        );
    }
}
