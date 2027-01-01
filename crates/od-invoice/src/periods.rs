//! Filters by a period: the months, quarters and years that Odoo's client offers for them.
//!
//! `scripts/oracle/export_periods.py` has the client itself say which there are on a day,
//! what each stands for, and how it is called in every language.

use ruff_python_polyfill::{Date, Exc, Host as _, R};
use serde_json::{json, Value as Json};

use crate::Session;

const SAID: &str = include_str!("../../../harvest/views/periods.tsv");

/// The periods that a filter can be set to, on the day of the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Period {
    /// The field of a date.
    field: String,
    pub options: Vec<Choice>,
    /// How the client writes 0 to 9.
    digits: Vec<String>,
}

/// One that the client offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub id: String,
    pub caption: String,
    /// The number of its group: the years are by themselves.
    pub group: u64,
    kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    Year(i64),
    /// A month or a quarter.
    Part {
        months: (i64, i64),
        /// What it is called with a year in the place of `{}`.
        caption: String,
        /// The year that is taken with it where none is chosen yet.
        year: String,
    },
}

fn wrong() -> Exc {
    Exc::type_error("the periods of a filter")
}

impl Period {
    /// Those of today, for whichever field.
    pub(crate) fn of_session(session: &Session) -> R<Self> {
        Self::on(session.store.today(None)?, &session.language())
    }

    /// The same of a filter by this field.
    pub(crate) fn of(&self, field: &str) -> Self {
        let field = field.to_owned();
        Self {
            field,
            ..self.clone()
        }
    }

    pub(crate) fn on(today: Date, language: &str) -> R<Self> {
        let rows = || SAID.lines().filter_map(|line| line.split_once('\t'));
        let of = |language: &str| {
            let (_, said) =
                rows().find(|(all, _)| all.split(',').any(|known| known == language))?;
            serde_json::from_str::<Json>(said).ok()
        };
        let day = today.to_string();
        let mut day = day.split('-').map(str::parse::<i64>);
        let (Some(Ok(now)), Some(Ok(month))) = (day.next(), day.next()) else {
            return Err(wrong());
        };
        let read = || {
            let months = of("*")?;
            let said = of(language).or_else(|| of("en_US"))?;
            // They stand there as 1 to 9 and 0.
            let mut digits = said[0].as_array()?.get(..10)?.to_vec();
            digits.rotate_right(1);
            let digits = digits.iter().map(|digit| Some(digit.as_str()?.to_owned()));
            let digits = digits.collect::<Option<Vec<String>>>()?;
            let mut options = Vec::new();
            for of in months[usize::try_from(month - 1).ok()?].as_array()? {
                let (id, kind) = (of[0].as_str()?, of[1].as_str()?);
                let (caption, kind) = if kind == "year" {
                    let year = now + of[3].as_i64()?;
                    (written(&digits, year), Kind::Year(year))
                } else {
                    let months = (of[3].as_i64()?, of[4].as_i64()?);
                    let month = months.0.to_string();
                    let names = &said[1][if kind == "month" { &*month } else { id }];
                    let part = Kind::Part {
                        months,
                        caption: names[1].as_str()?.to_owned(),
                        year: of[5].as_str()?.to_owned(),
                    };
                    (names[0].as_str()?.to_owned(), part)
                };
                options.push(Choice {
                    id: id.to_owned(),
                    caption,
                    group: of[2].as_u64()?,
                    kind,
                });
            }
            Some(Self {
                field: String::new(),
                options,
                digits,
            })
        };
        read().ok_or_else(wrong)
    }

    fn year_in(&self, chosen: &[&str]) -> bool {
        let year = |of: &&Choice| matches!(of.kind, Kind::Year(_));
        let mut years = self.options.iter().filter(year);
        years.any(|of| chosen.contains(&&*of.id))
    }

    /// What is chosen after a click on one of them, as `toggleDateFilter` of the client.
    #[must_use]
    pub fn toggled<'a>(&'a self, chosen: &[&'a str], id: &'a str) -> Vec<&'a str> {
        let mut all = chosen.to_vec();
        if all.contains(&id) {
            all.retain(|of| *of != id);
            // A month stands for nothing without a year.
            if !self.year_in(&all) {
                all.clear();
            }
            return all;
        }
        all.push(id);
        if !self.year_in(&all) {
            let of = self.options.iter().find(|of| of.id == id);
            if let Some(Kind::Part { year, .. }) = of.map(|of| &of.kind) {
                all.push(year);
            }
        }
        all
    }

    /// Each time that these stand for, in the order of the client: its year, its first and
    /// its last month, and what it is called.
    fn ranges(&self, chosen: &[&str]) -> Vec<(i64, (i64, i64), String)> {
        let (mut years, mut parts) = (Vec::new(), Vec::new());
        for of in self.options.iter().filter(|of| chosen.contains(&&*of.id)) {
            match &of.kind {
                Kind::Year(year) => years.push(*year),
                Kind::Part {
                    months, caption, ..
                } => parts.push((months.1 > months.0, *months, caption)),
            }
        }
        years.sort_unstable();
        // The months stand before the quarters.
        parts.sort_unstable();
        let of_year = |year: i64| {
            let called = written(&self.digits, year);
            let parts = parts.iter().map({
                let called = called.clone();
                move |(_, months, caption)| (year, *months, caption.replace("{}", &called))
            });
            let whole = parts.len() == 0;
            parts.chain(whole.then_some((year, (1, 12), called)))
        };
        years.into_iter().flat_map(of_year).collect()
    }

    /// What these are called together, and nothing where they stand for none.
    #[must_use]
    pub fn called(&self, chosen: &[&str]) -> String {
        let ranges = self.ranges(chosen).into_iter();
        ranges.map(|(.., name)| name).collect::<Vec<_>>().join("/")
    }

    /// What is found with these, as a domain of Odoo.
    pub(crate) fn domain(&self, chosen: &[&str]) -> Json {
        let ranges = self.ranges(chosen);
        let mut all: Vec<Json> = ranges.iter().skip(1).map(|_| json!("|")).collect();
        for (year, (first, last), _) in ranges {
            let end = (28..=31)
                .rev()
                .find(|day| Date::new(year, last, *day).is_ok());
            let end = end.unwrap_or(28);
            all.extend([
                json!("&"),
                json!({ "tuple": [self.field, ">=", format!("{year:04}-{first:02}-01")] }),
                json!({ "tuple": [self.field, "<=", format!("{year:04}-{last:02}-{end:02}")] }),
            ]);
        }
        all.into()
    }
}

fn written(digits: &[String], year: i64) -> String {
    let digit = |digit: char| digit.to_digit(10).and_then(|at| digits.get(at as usize));
    let text = year.to_string();
    text.chars().filter_map(digit).map(String::as_str).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn period(day: &str, language: &str) -> Period {
        Period::on(Date::parse(day).unwrap(), language)
            .unwrap()
            .of("date")
    }

    #[test]
    fn the_months_before_this_one_can_be_of_the_last_year() {
        let of = period("2027-01-31", "de_DE");
        let captions: Vec<&str> = of.options.iter().map(|of| &*of.caption).collect();
        assert_eq!(
            captions,
            ["Januar", "Dezember", "November", "Q4", "Q3", "Q2", "Q1", "2027", "2026", "2025"]
        );
        let chosen = of.toggled(&[], "month-1");
        assert_eq!(chosen, ["month-1", "year-1"]);
        assert_eq!(of.called(&chosen), "Dezember 2026");
        // One more month stands in the same years, whichever the client would take with it.
        let more = of.toggled(&chosen, "month");
        assert_eq!(of.called(&more), "Januar 2026/Dezember 2026");
        let years = of.toggled(&more, "year");
        assert_eq!(
            of.called(&years),
            "Januar 2026/Dezember 2026/Januar 2027/Dezember 2027"
        );
        // Without its last year nothing is chosen.
        assert!(of.toggled(&more, "year-1").is_empty());
        assert_eq!(of.toggled(&years, "year-1"), ["month-1", "month", "year"]);
    }

    #[test]
    fn a_period_is_found_from_its_first_to_its_last_day() {
        let of = period("2024-04-30", "en_US");
        let tuple = |operator: &str, day: &str| json!({ "tuple": ["date", operator, day] });
        assert_eq!(
            of.domain(&["month-2", "year", "third_quarter"]),
            json!([
                "|",
                "&",
                tuple(">=", "2024-02-01"),
                tuple("<=", "2024-02-29"),
                "&",
                tuple(">=", "2024-07-01"),
                tuple("<=", "2024-09-30")
            ])
        );
        assert_eq!(
            of.domain(&["year-1"]),
            json!(["&", tuple(">=", "2023-01-01"), tuple("<=", "2023-12-31")])
        );
        // A month alone stands for nothing, and one that is not offered neither.
        assert_eq!(of.domain(&["month", "week"]), json!([]));
    }

    #[test]
    fn a_year_is_written_in_the_digits_of_the_language() {
        let of = period("2026-07-01", "ar_001");
        assert_eq!(of.called(&["month", "year"]), "٢٠٢٦ يوليو");
        assert_eq!(period("2026-07-01", "xx_XX"), period("2026-07-01", "en_US"));
    }
}
