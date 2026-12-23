//! Document numbering: a port of Odoo's `sequence.mixin` and of the
//! `account.move` overrides of it.
//!
//! Odoo keeps no counter. The next number is derived from the last document's
//! name: the name's shape says when the numbering restarts ([`Reset`]) and how
//! to print the successor ([`Format`]).

use chrono::{Datelike, Days, Months, NaiveDate};
use fancy_regex::{Captures, Regex};
use std::sync::LazyLock;

const PREFIX: &str = r"(?P<prefix1>.*?)";
const PREFIX2: &str = r"(?P<prefix2>\D)";
const PREFIX3: &str = r"(?P<prefix3>\D+?)";
const SEQ: &str = r"(?P<seq>\d*)";
const MONTH: &str = r"(?P<month>(0[1-9]|1[0-2]))";
const YEAR: &str = r"(?P<year>((?<=\D)|(?<=^))((19|20|21)\d{2}|(\d{2}(?=\D))))";
const YEAR_END: &str = r"(?P<year_end>((?<=\D)|(?<=^))((19|20|21)\d{2}|(\d{2}(?=\D))))";
const SUFFIX: &str = r"(?P<suffix>\D*?)";

fn year_range_month_source() -> String {
    format!(
        "^{PREFIX}{YEAR}{PREFIX2}{YEAR_END}(?P<prefix3>\\D){MONTH}(?P<prefix4>\\D+?){SEQ}{SUFFIX}$"
    )
}
fn month_source() -> String {
    format!("^{PREFIX}{YEAR}(?P<prefix2>\\D*?){MONTH}{PREFIX3}{SEQ}{SUFFIX}$")
}
fn year_range_source() -> String {
    format!("^(?:{PREFIX}{YEAR}{PREFIX2}{YEAR_END}{PREFIX3})?{SEQ}{SUFFIX}$")
}
fn year_source() -> String {
    format!(
        "^{PREFIX}(?P<year>((?<=\\D)|(?<=^))((19|20|21)?\\d{{2}}))(?P<prefix2>\\D+?){SEQ}{SUFFIX}$"
    )
}
fn never_source() -> String {
    format!("^{PREFIX}(?P<seq>\\d{{0,9}}){SUFFIX}$")
}

/// When a numbering restarts at 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reset {
    /// Every month of a fiscal-year range (`MISC/24-25/01/0001`).
    YearRangeMonth,
    /// Every month (`MISC/2025/01/0001`).
    Month,
    /// Every fiscal year (`INV/24-25/0001`).
    YearRange,
    /// Every calendar year (`INV/2025/00001`).
    Year,
    /// Never (`INV0001`).
    Never,
}

struct Shape {
    reset: Reset,
    regex: Regex,
    source: String,
    /// The groups that make up the name, in order.
    parts: &'static [&'static str],
}

// In the order `_deduce_sequence_number_reset` tries them.
static SHAPES: LazyLock<Vec<Shape>> = LazyLock::new(|| {
    [
        (
            Reset::YearRangeMonth,
            year_range_month_source(),
            &[
                "prefix1", "year", "prefix2", "year_end", "prefix3", "month", "prefix4", "seq",
                "suffix",
            ][..],
        ),
        (
            Reset::Month,
            month_source(),
            &[
                "prefix1", "year", "prefix2", "month", "prefix3", "seq", "suffix",
            ],
        ),
        (
            Reset::YearRange,
            year_range_source(),
            &[
                "prefix1", "year", "prefix2", "year_end", "prefix3", "seq", "suffix",
            ],
        ),
        (
            Reset::Year,
            year_source(),
            &["prefix1", "year", "prefix2", "seq", "suffix"],
        ),
        (Reset::Never, never_source(), &["prefix1", "seq", "suffix"]),
    ]
    .into_iter()
    .map(|(reset, source, parts)| Shape {
        reset,
        regex: Regex::new(&source).expect("static sequence regex"),
        source,
        parts,
    })
    .collect()
});

fn group<'t>(caps: &Captures<'t>, name: &str) -> Option<&'t str> {
    caps.name(name).map(|m| m.as_str())
}

fn truncate_year(year: i32, digits: usize) -> i32 {
    year % 10_i32.pow(u32::try_from(digits).unwrap_or(9).min(9))
}

fn matching_shape(name: &str) -> (&'static Shape, Captures<'_>) {
    for shape in SHAPES.iter() {
        // A backtracking error counts as no match: the last shape has no
        // lookaround and always matches a one-line name.
        let Ok(Some(caps)) = shape.regex.captures(name) else {
            continue;
        };
        if let (Some(year), Some(year_end)) = (group(&caps, "year"), group(&caps, "year_end")) {
            let (Ok(y), Ok(ye)) = (year.parse::<i32>(), year_end.parse::<i32>()) else {
                continue;
            };
            // A range covers two consecutive years.
            if year.len() < year_end.len() || truncate_year(y + 1, year_end.len()) != ye {
                continue;
            }
        }
        let required: &[&str] = match shape.reset {
            Reset::YearRangeMonth => &["seq", "year", "year_end", "month"],
            Reset::Month => &["seq", "month", "year"],
            Reset::YearRange => &["seq", "year", "year_end"],
            Reset::Year => &["seq", "year"],
            Reset::Never => &["seq"],
        };
        if required.iter().all(|g| group(&caps, g).is_some()) {
            return (shape, caps);
        }
    }
    unreachable!("the `never` shape matches every one-line name")
}

/// Whether this module reads `name` as Odoo does. It does not when the name
/// has a digit outside ASCII, which Python's `\d` and `int()` accept, or a
/// number longer than the nine digits Odoo stores in `sequence_number`.
#[must_use]
pub fn is_supported(name: &str) -> bool {
    let (_, caps) = matching_shape(first_line(name));
    has_only_ascii_digits(name) && group(&caps, "seq").is_none_or(|s| s.len() <= 9)
}

/// Whether every digit of `text` is an ASCII digit.
pub(crate) fn has_only_ascii_digits(text: &str) -> bool {
    !text.chars().any(|c| c.is_numeric() && !c.is_ascii_digit())
}

/// `_deduce_sequence_number_reset`.
#[must_use]
pub fn deduce_reset(name: &str) -> Reset {
    matching_shape(first_line(name)).0.reset
}

fn first_line(name: &str) -> &str {
    name.split('\n').next().unwrap_or_default()
}

/// The printable shape of a name (`_get_sequence_format_param`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Format {
    /// When this numbering restarts.
    pub reset: Reset,
    /// The number itself.
    pub seq: i32,
    seq_len: usize,
    year: i32,
    year_len: usize,
    year_end: i32,
    year_end_len: usize,
    month: u32,
    parts: Vec<Part>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Text(String),
    Seq,
    Year,
    YearEnd,
    Month,
}

impl Format {
    /// Reads the shape of `name`.
    #[must_use]
    pub fn parse(name: &str) -> Self {
        let (shape, caps) = matching_shape(first_line(name));
        let text = |g: &str| group(&caps, g).unwrap_or_default().to_string();
        let int = |g: &str| {
            group(&caps, g)
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(0)
        };
        let len = |g: &str| group(&caps, g).map_or(0, str::len);
        // Without a number, the text is a prefix and not a suffix.
        let no_seq = len("seq") == 0;
        let parts = shape
            .parts
            .iter()
            .map(|&g| match g {
                "seq" => Part::Seq,
                "year" => Part::Year,
                "year_end" => Part::YearEnd,
                "month" => Part::Month,
                "prefix1" if no_seq => Part::Text(text("suffix")),
                "suffix" if no_seq => Part::Text(String::new()),
                _ => Part::Text(text(g)),
            })
            .collect();
        Self {
            reset: shape.reset,
            seq: int("seq"),
            seq_len: len("seq"),
            year: int("year"),
            year_len: len("year"),
            year_end: int("year_end"),
            year_end_len: len("year_end"),
            month: u32::try_from(int("month")).unwrap_or(0),
            parts,
        }
    }

    /// Starts this numbering anew for `date` (the first document of a period).
    #[must_use]
    pub fn restarted(mut self, date: NaiveDate, fiscal: FiscalYearEnd) -> Self {
        let (start, end) = period_years(self.reset, date, fiscal);
        self.seq = 0;
        self.year = truncate_year(start, self.year_len);
        self.year_end = truncate_year(end, self.year_end_len);
        self.month = date.month();
        self
    }

    /// Prints the name with number `seq`.
    #[must_use]
    pub fn print(&self, seq: i32) -> String {
        self.parts
            .iter()
            .map(|part| match part {
                Part::Text(t) => t.clone(),
                Part::Seq => format!("{seq:0w$}", w = self.seq_len),
                Part::Year => format!("{:0w$}", self.year, w = self.year_len),
                Part::YearEnd => format!("{:0w$}", self.year_end, w = self.year_end_len),
                Part::Month => format!("{:02}", self.month),
            })
            .collect()
    }

    /// Whether the name this was read from fits `date`
    /// (`_sequence_matches_date`).
    #[must_use]
    pub fn matches_date(&self, date: NaiveDate, fiscal: FiscalYearEnd) -> bool {
        let (start, end) = period_years(self.reset, date, fiscal);
        let same = |value: i32, year: i32| {
            value == 0 || value == truncate_year(year, value.to_string().len())
        };
        same(self.year, start)
            && same(self.year_end, end)
            && (self.month == 0 || self.month == date.month())
    }

    /// The text after the number (`_get_sequence_suffix`).
    #[must_use]
    pub fn suffix(&self) -> &str {
        match self.parts.last() {
            Some(Part::Text(t)) => t,
            _ => "",
        }
    }
}

/// `_compute_split_sequence`: the prefix and the number of a name.
#[must_use]
pub fn split(name: &str) -> (String, i32) {
    let line = first_line(name);
    let Ok(Some(caps)) = SHAPES[4].regex.captures(line) else {
        return (name.to_string(), 0);
    };
    let Some(seq) = caps.name("seq") else {
        return (name.to_string(), 0);
    };
    (
        name[..seq.start()].to_string(),
        seq.as_str().parse().unwrap_or(0),
    )
}

/// The last day of a company's fiscal year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FiscalYearEnd {
    /// `res.company.fiscalyear_last_month`, 1 to 12.
    pub month: u32,
    /// `res.company.fiscalyear_last_day`.
    pub day: u32,
}

impl FiscalYearEnd {
    fn is_staggered(self) -> bool {
        self.month != 12 || self.day != 31
    }

    fn in_year(self, year: i32) -> NaiveDate {
        let last = last_day_of_month(year, self.month);
        let day = if self.month == 2 && (self.day == 28 || self.day == last.day()) {
            last.day()
        } else {
            self.day.min(last.day())
        };
        last.with_day(day).unwrap_or(last)
    }

    /// The fiscal year that contains `date`, both ends inclusive.
    #[must_use]
    pub fn range(self, date: NaiveDate) -> (NaiveDate, NaiveDate) {
        let end = self.in_year(date.year());
        if date <= end {
            (self.in_year(date.year() - 1) + Days::new(1), end)
        } else {
            (end + Days::new(1), self.in_year(date.year() + 1))
        }
    }
}

/// The last day of a month.
#[must_use]
pub fn last_day_of_month(year: i32, month: u32) -> NaiveDate {
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(NaiveDate::MIN);
    first + Months::new(1) - Days::new(1)
}

fn period_years(reset: Reset, date: NaiveDate, fiscal: FiscalYearEnd) -> (i32, i32) {
    match reset {
        Reset::Month | Reset::Year => (date.year(), date.year()),
        Reset::YearRange | Reset::YearRangeMonth => {
            let (start, end) = fiscal.range(date);
            (start.year(), end.year())
        }
        Reset::Never => (1, 9999),
    }
}

/// The dates that share one numbering with `date` (`_get_sequence_date_range`).
#[must_use]
pub fn period(reset: Reset, date: NaiveDate, fiscal: FiscalYearEnd) -> (NaiveDate, NaiveDate) {
    let ymd = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap_or(date);
    match reset {
        Reset::Year => (ymd(date.year(), 1, 1), ymd(date.year(), 12, 31)),
        Reset::Month => (
            ymd(date.year(), date.month(), 1),
            last_day_of_month(date.year(), date.month()),
        ),
        Reset::YearRangeMonth => {
            let first = ymd(date.year(), date.month(), 1);
            let last = last_day_of_month(date.year(), date.month());
            // A fiscal year that ends within this month splits it in two.
            if fiscal.month != date.month() || fiscal.day >= last.day() {
                (first, last)
            } else if date.day() <= fiscal.day {
                (first, first + Days::new(u64::from(fiscal.day) - 1))
            } else {
                (first + Days::new(u64::from(fiscal.day)), last)
            }
        }
        Reset::YearRange => fiscal.range(date),
        Reset::Never => (ymd(1, 1, 1), ymd(9999, 12, 31)),
    }
}

/// The `PostgreSQL` regex that keeps names of a finer numbering out of the
/// lookup for a coarser one (`anti_regex` in `_get_last_sequence_domain`).
#[must_use]
pub fn anti_regex(reset: Reset) -> Option<String> {
    let finer = match reset {
        Reset::Year | Reset::YearRange => &SHAPES[1].source,
        Reset::Never => &SHAPES[3].source,
        Reset::Month | Reset::YearRangeMonth => return None,
    };
    let head = finer.split("(?P<seq>").next().unwrap_or_default();
    Some(strip_group_names(head) + "$")
}

fn strip_group_names(regex: &str) -> String {
    let mut out = String::new();
    let mut rest = regex;
    while let Some(i) = rest.find("?P<") {
        out.push_str(&rest[..i]);
        out.push_str("?:");
        rest = rest[i..].split_once('>').map_or("", |(_, tail)| tail);
    }
    out + rest
}

/// What [`starting_name`] needs to know about a document and its journal.
#[derive(Debug, Clone, Copy)]
pub struct Start<'a> {
    /// `account.journal.code`.
    pub journal_code: &'a str,
    /// The journal type is one of sale, bank, cash and credit, which are
    /// numbered per year; the others are numbered per month.
    pub yearly: bool,
    /// The document is a refund in a journal with its own refund numbering.
    pub refund: bool,
    /// The document is a payment in a journal with its own payment numbering.
    pub payment: bool,
}

/// The name before the first one of a journal (`_get_starting_sequence`).
#[must_use]
pub fn starting_name(start: Start<'_>, date: NaiveDate, fiscal: FiscalYearEnd) -> String {
    let staggered = fiscal.is_staggered();
    let year = if staggered {
        // `min(last_day, month length)`, without the February rule of
        // `FiscalYearEnd::in_year`.
        let last = last_day_of_month(date.year(), fiscal.month);
        let end = last.with_day(fiscal.day.min(last.day())).unwrap_or(last);
        let first = if date > end {
            date.year()
        } else {
            date.year() - 1
        };
        format!("{:02}-{:02}", first % 100, (first + 1) % 100)
    } else {
        format!("{:04}", date.year())
    };
    let code = start.journal_code;
    let mut name = if start.yearly {
        let zeros = if staggered { "0000" } else { "00000" };
        format!("{code}/{year}/{zeros}")
    } else {
        format!("{code}/{year}/{:02}/0000", date.month())
    };
    if start.refund {
        name.insert(0, 'R');
    }
    if start.payment {
        name.insert(0, 'P');
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).expect("date")
    }
    const CALENDAR: FiscalYearEnd = FiscalYearEnd { month: 12, day: 31 };

    #[test]
    fn a_name_without_a_number_keeps_its_text_as_the_prefix() {
        let f = Format::parse("ABC");
        assert_eq!(f.reset, Reset::Never);
        assert_eq!(f.print(1), "ABC1");
    }

    #[test]
    fn february_end_follows_the_leap_year() {
        let fiscal = FiscalYearEnd { month: 2, day: 28 };
        assert_eq!(
            fiscal.range(d(2024, 2, 29)),
            (d(2023, 3, 1), d(2024, 2, 29))
        );
        assert_eq!(fiscal.range(d(2024, 3, 1)), (d(2024, 3, 1), d(2025, 2, 28)));
    }

    #[test]
    fn a_name_only_fits_its_own_period() {
        let f = Format::parse("MISC/2025/01/0004");
        assert!(f.matches_date(d(2025, 1, 31), CALENDAR));
        assert!(!f.matches_date(d(2025, 2, 1), CALENDAR));
        assert!(!f.matches_date(d(2026, 1, 1), CALENDAR));
    }
}
