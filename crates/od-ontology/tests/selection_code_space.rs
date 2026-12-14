//! G5c gap 3 — a selection field's code space has no source.
//!
//! OGAR's vocabulary can carry a code space (`ogar_vocab::EnumSource`:
//! `Static`, `Computed`, `Add`, `Unlabeled`, `Unresolved`, `Invalid`), but the
//! Python lift of the pinned `account_move.py` yields no enum declarations at
//! all. This file pins that gap and the shape each of the nine selection
//! fields would need, so the test fails (and must be re-pinned) the day the
//! lift starts carrying them. No code space is hand-written here.

use od_ontology::behaviour_ledger::PINNED_SOURCE;
use od_ontology::compile_source;

const ORE: &str = include_str!("../../../data/account_move.9cd6f090.ore.ndjson");

const NINE: [&str; 9] = [
    "auto_post",
    "company_price_include",
    "move_sent_values",
    "move_type",
    "payment_state",
    "qr_code_method",
    "state",
    "status_in_payment",
    "tax_calculation_rounding_method",
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Literal,
    Constant,
    ConstantPlusLiteral,
    Related,
    Lambda,
}

/// (field, 1-based line of its `fields.Selection(` in PINNED_SOURCE, shape)
const TABLE: [(&str, usize, Shape); 9] = [
    ("state", 130, Shape::Literal),
    ("move_type", 143, Shape::Literal),
    ("auto_post", 294, Shape::Literal),
    ("move_sent_values", 675, Shape::Literal),
    ("payment_state", 606, Shape::Constant),
    ("status_in_payment", 613, Shape::ConstantPlusLiteral),
    ("company_price_include", 333, Shape::Related),
    ("tax_calculation_rounding_method", 415, Shape::Related),
    ("qr_code_method", 489, Shape::Lambda),
];

fn sorted_nine() -> Vec<String> {
    let mut v: Vec<String> = NINE.iter().map(|s| s.to_string()).collect();
    v.sort();
    v
}

fn account_move() -> ogar_vocab::Class {
    compile_source(PINNED_SOURCE)
        .into_iter()
        .map(|c| c.class)
        .find(|c| c.name == "account_move")
        .expect("pinned source lifts an account_move class")
}

#[test]
fn the_lift_carries_selection_types_but_no_code_space() {
    let class = account_move();
    assert!(
        class.enums.is_empty(),
        "the lift now carries enum declarations; re-pin this gap: {} found",
        class.enums.len()
    );
    let mut selections: Vec<String> = class
        .attributes
        .iter()
        .filter(|a| a.type_name.as_deref() == Some("selection"))
        .map(|a| a.name.clone())
        .collect();
    selections.sort();
    assert_eq!(selections, sorted_nine());
}

#[test]
fn the_ore_and_the_lift_agree_on_the_nine_selection_fields() {
    let mut from_ore: Vec<String> = ORE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<serde_json::Value>(l).expect("ore line is JSON"))
        .filter(|v| v["p"] == "field_type" && v["o"] == "selection")
        .map(|v| {
            let s = v["s"].as_str().expect("subject is a string");
            s.strip_prefix("odoo:account_move.")
                .expect("subject is an account_move field")
                .to_string()
        })
        .collect();
    from_ore.sort();
    assert_eq!(from_ore, sorted_nine());
}

/// The source text of the call starting at 1-based `line`, through the line
/// on which the parenthesis depth returns to zero.
fn declaration(line: usize) -> String {
    let mut depth: i32 = 0;
    let mut out = Vec::new();
    for l in PINNED_SOURCE.lines().skip(line - 1) {
        out.push(l);
        depth += l.matches('(').count() as i32;
        depth -= l.matches(')').count() as i32;
        if depth <= 0 {
            break;
        }
    }
    out.join("\n")
}

#[test]
fn each_declaration_has_the_shape_recorded_here() {
    let mut counts = [0usize; 5];
    let mut names: Vec<String> = Vec::new();
    for (name, line, shape) in TABLE {
        let decl = declaration(line);
        assert!(
            decl.trim()
                .starts_with(&format!("{name} = fields.Selection(")),
            "line {line} is not the {name} declaration: {decl}"
        );
        let ok = match shape {
            Shape::Literal => decl.contains("selection=["),
            Shape::Constant => {
                decl.contains("selection=PAYMENT_STATE_SELECTION") && !decl.contains("+ [")
            }
            Shape::ConstantPlusLiteral => decl.contains("selection=PAYMENT_STATE_SELECTION + ["),
            Shape::Related => decl.contains("related=") && !decl.contains("selection="),
            Shape::Lambda => decl.contains("selection=lambda"),
        };
        assert!(ok, "{name} is not {shape:?}: {decl}");
        let idx = match shape {
            Shape::Literal => 0,
            Shape::Constant => 1,
            Shape::ConstantPlusLiteral => 2,
            Shape::Related => 3,
            Shape::Lambda => 4,
        };
        counts[idx] += 1;
        names.push(name.to_string());
    }
    assert_eq!(counts, [4, 1, 1, 2, 1]);
    names.sort();
    assert_eq!(names, sorted_nine());
}

#[test]
fn auto_post_has_a_static_code_space_in_the_source_only() {
    let lines: Vec<&str> = PINNED_SOURCE.lines().collect();
    let got: Vec<&str> = lines[296..301].iter().map(|l| l.trim()).collect();
    assert_eq!(
        got,
        [
            "('no', 'No'),",
            "('at_date', 'At Date'),",
            "('monthly', 'Monthly'),",
            "('quarterly', 'Quarterly'),",
            "('yearly', 'Yearly'),",
        ]
    );
    let class = account_move();
    assert!(
        class.enums.iter().all(|e| e.column != "auto_post"),
        "the lift now carries auto_post's code space; re-pin this gap"
    );
}
