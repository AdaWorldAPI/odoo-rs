//! G5c: one bounded account.move computation as a source-level witness,
//! `_compute_auto_post_until`. Proposed binding in
//! `docs/G5C-AUTO-POST-UNTIL.md`; nothing here executes it.

use od_ontology::behaviour_ledger::{ledger, Mapping, PINNED_SOURCE};
use od_ontology::codebook::Codebook;
use od_ontology::method_census::census;
use ogar_vocab::effect_class::EffectClass;

const TSV: &str = include_str!("../../../data/codebook.tsv");
const ORE: &str = include_str!("../../../data/account_move.9cd6f090.ore.ndjson");

fn line(n: usize) -> &'static str {
    PINNED_SOURCE.lines().nth(n - 1).unwrap().trim()
}

#[test]
fn the_source_says_what_the_witness_claims() {
    assert_eq!(line(878), "@api.depends('auto_post')");
    assert_eq!(line(879), "def _compute_auto_post_until(self):");
    assert_eq!(line(881), "if record.auto_post in ('no', 'at_date'):");
    assert_eq!(line(882), "record.auto_post_until = False");
    assert_eq!(
        line(308),
        "compute='_compute_auto_post_until', store=True, readonly=False,"
    );
}

#[test]
fn inputs_and_outputs_are_one_read_and_one_write_on_page_one() {
    let m = &census()["_compute_auto_post_until"];
    assert_eq!(m.reads.iter().collect::<Vec<_>>(), ["auto_post"]);
    assert_eq!(m.writes.iter().collect::<Vec<_>>(), ["auto_post_until"]);
    assert_eq!(m.computes.iter().collect::<Vec<_>>(), ["auto_post_until"]);
    assert_eq!(m.depends.iter().collect::<Vec<_>>(), ["auto_post"]);
    assert!(m.calls.is_empty() && m.calls_unresolved.is_empty() && m.depends_paths.is_empty());

    let cb = Codebook::from_tsv(TSV).unwrap();
    assert_eq!(
        cb.code_of("odoo:account_move.auto_post"),
        Some(("account_move.field", 39))
    );
    assert_eq!(
        cb.code_of("odoo:account_move.auto_post_until"),
        Some(("account_move.field", 40))
    );
}

#[test]
fn the_mapping_is_a_missing_contract_not_a_simulated_success() {
    let r = &ledger()["_compute_auto_post_until"];
    assert_eq!(r.class, EffectClass::FieldTransform);
    assert_eq!(r.mapping, Mapping::MissingContract);
    assert!(!r.class.is_f000_admissible());
}

#[test]
fn the_guard_and_the_selection_codes_are_missing_from_the_ore() {
    // The source write is guarded (line 881); the ore records it as an
    // unconditional writes_field and carries no guard for the method.
    let facts: Vec<(String, String, String)> = ORE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            let g = |k: &str| v[k].as_str().unwrap().to_owned();
            (g("s"), g("p"), g("o"))
        })
        .collect();
    let of = |s: &str| -> Vec<&str> {
        facts
            .iter()
            .filter(|(x, _, _)| x == s)
            .map(|(_, p, _)| p.as_str())
            .collect()
    };
    let mut preds = of("odoo:account_move._compute_auto_post_until");
    preds.sort_unstable();
    assert_eq!(preds, ["rdf:type", "reads_field", "writes_field"]);
    // auto_post is typed a selection, but its value list ('no', 'at_date',
    // 'monthly', …) is not in the ore, so the guard's codes have no source.
    let mut field = of("odoo:account_move.auto_post");
    field.sort_unstable();
    assert_eq!(field, ["column_not_null", "field_type", "rdf:type"]);
    assert!(PINNED_SOURCE.contains("('at_date', 'At Date'),"));
}
