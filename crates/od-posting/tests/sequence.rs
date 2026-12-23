//! The sequence port against what Odoo 19 answered for the same inputs
//! (`tests/fixtures/sequence.observed.json`).

use chrono::NaiveDate;
use od_posting::sequence::{
    deduce_reset, is_supported, period, split, starting_name, FiscalYearEnd, Format, Reset, Start,
};
use serde_json::Value;

fn observed() -> Value {
    serde_json::from_str(include_str!("fixtures/sequence.observed.json")).expect("fixture")
}
fn text(v: &Value) -> &str {
    v.as_str().expect("string")
}
fn date(v: &Value) -> NaiveDate {
    text(v).parse().expect("date")
}
fn fiscal(case: &Value) -> FiscalYearEnd {
    let n = |i: usize| u32::try_from(case[i].as_u64().expect("int")).expect("u32");
    FiscalYearEnd {
        month: n(0),
        day: n(1),
    }
}
fn reset_name(reset: Reset) -> &'static str {
    match reset {
        Reset::YearRangeMonth => "year_range_month",
        Reset::Month => "month",
        Reset::YearRange => "year_range",
        Reset::Year => "year",
        Reset::Never => "never",
    }
}

#[test]
fn names_are_read_and_continued_as_odoo_does() {
    let observed = observed();
    let names = observed["names"].as_object().expect("names");
    assert_eq!(names.len(), 39);
    for (name, want) in names {
        let format = Format::parse(name);
        assert_eq!(
            reset_name(deduce_reset(name)),
            text(&want["reset"]),
            "{name}"
        );
        assert_eq!(i64::from(format.seq), want["seq"], "{name}");
        assert_eq!(format.print(format.seq), text(&want["roundtrip"]), "{name}");
        assert_eq!(format.print(format.seq + 1), text(&want["next"]), "{name}");
        assert_eq!(format.suffix(), text(&want["suffix"]), "{name}");
        let (prefix, number) = split(name);
        assert_eq!(prefix, text(&want["split"][0]), "{name}");
        assert_eq!(i64::from(number), want["split"][1], "{name}");
    }
}

#[test]
fn periods_restarts_and_date_checks_agree() {
    let observed = observed();
    let cases = observed["cases"].as_array().expect("cases");
    let (mut fit, mut unfit) = (0, 0);
    for case in cases {
        let (fiscal, day, name) = (fiscal(case), date(&case[2]), text(&case[3]));
        let format = Format::parse(name);
        assert_eq!(
            period(format.reset, day, fiscal),
            (date(&case[4]), date(&case[5])),
            "{case}"
        );
        assert_eq!(
            format.clone().restarted(day, fiscal).print(1),
            text(&case[6]),
            "{case}"
        );
        let fits = format.matches_date(day, fiscal);
        assert_eq!(fits, case[7], "{case}");
        if fits {
            fit += 1;
        } else {
            unfit += 1;
        }
    }
    assert!(
        fit > 300 && unfit > 300,
        "both answers occur: {fit}/{unfit}"
    );
}

#[test]
fn starting_names_agree() {
    let observed = observed();
    for case in observed["start"].as_array().expect("start") {
        let start = Start {
            journal_code: text(&case[4]),
            yearly: text(&case[3]) != "general",
            refund: false,
            payment: false,
        };
        assert_eq!(
            starting_name(start, date(&case[2]), fiscal(case)),
            text(&case[5]),
            "{case}"
        );
    }
}

#[test]
fn a_number_this_module_would_misread_is_not_supported() {
    for name in [
        "INV/2025/00001",
        "INV/2025/999999999",
        "ABC",
        "",
        "2025-4711/01/0003",
    ] {
        assert!(is_supported(name), "{name}");
    }
    for name in [
        "INV/2025/2147483648",
        "INV/2025/\u{660}\u{661}",
        "A\u{b2}/0001",
    ] {
        assert!(!is_supported(name), "{name}");
    }
}
