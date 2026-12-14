//! G5b: every declared account.move method maps to exactly one native
//! contract outcome; the numbers are pinned and the source is the pinned one.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use od_ontology::behaviour_ledger::{ledger, Gap, Mapping, PINNED_SOURCE};
use ogar_vocab::effect_class::EffectClass;
use sha2::{Digest, Sha256};

const PROVENANCE: &str = include_str!("../../../data/account_move.9cd6f090.ore.provenance.json");

#[test]
fn the_source_is_the_file_the_pinned_ore_was_harvested_from() {
    let p: serde_json::Value = serde_json::from_str(PROVENANCE).unwrap();
    let hex = Sha256::digest(PINNED_SOURCE.as_bytes())
        .iter()
        .fold(String::new(), |mut h, b| {
            let _ = write!(h, "{b:02x}");
            h
        });
    assert_eq!(p["file_sha256"].as_str(), Some(hex.as_str()));
    assert_eq!(
        p["file"].as_str(),
        Some("addons/account/models/account_move.py")
    );
}

#[test]
fn every_method_maps_to_exactly_one_outcome() {
    let l = ledger();
    assert_eq!(l.len(), 360);
    // Same method set as the per-method census.
    let census = od_ontology::method_census::census();
    assert!(l.keys().eq(census.keys()));

    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for r in l.values() {
        let k = match r.mapping {
            Mapping::Gate(c) => format!("gate {}", c.name()),
            Mapping::PolyfillCandidate => "polyfill candidate".to_owned(),
            Mapping::MissingContract => "missing contract".to_owned(),
            Mapping::MissingEvidence(g) => format!("missing evidence {g:?}"),
        };
        *by.entry(k).or_default() += 1;
    }
    let want: BTreeMap<String, usize> = [
        ("gate lifecycle_write", 54),
        ("gate validation", 4),
        ("polyfill candidate", 106),
        ("missing contract", 77),
        ("missing evidence WriteNotCaptured", 12),
        ("missing evidence DelegatesToEffect", 8),
        ("missing evidence DelegatesNoEffect", 61),
        ("missing evidence NoEvidence", 38),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v))
    .collect();
    assert_eq!(by, want);
    assert_eq!(by.values().sum::<usize>(), 360);
}

#[test]
fn ogar_classes_are_used_as_given() {
    let l = ledger();
    let mut dist: BTreeMap<&str, usize> = BTreeMap::new();
    for r in l.values() {
        *dist.entry(r.class.name()).or_default() += 1;
    }
    let want: BTreeMap<&str, usize> = [
        ("field_transform", 77),
        ("lifecycle_write", 54),
        ("unresolved", 225),
        ("validation", 4),
    ]
    .into_iter()
    .collect();
    assert_eq!(dist, want);
    // Nothing is F000-admissible from a def alone, and unknown fails closed.
    assert!(l.values().all(|r| !r.class.is_f000_admissible()));
    assert!(l.values().all(|r| r.class.requires_gate()));
}

#[test]
fn named_methods_land_where_their_evidence_puts_them() {
    let l = ledger();
    assert_eq!(
        l["_post"].mapping,
        Mapping::Gate(EffectClass::LifecycleWrite)
    );
    assert_eq!(
        l["button_draft"].mapping,
        Mapping::Gate(EffectClass::LifecycleWrite)
    );
    assert_eq!(l["_compute_amount"].mapping, Mapping::MissingContract);
    assert_eq!(l["_compute_date"].mapping, Mapping::MissingContract);
    // Its write goes through recordsets the producer does not bind (G5a).
    assert_eq!(
        l["_compute_payment_state"].mapping,
        Mapping::MissingEvidence(Gap::WriteNotCaptured)
    );
    // A helper that returns a value from reads: a query candidate.
    assert_eq!(
        l["_get_accounting_date_source"].mapping,
        Mapping::PolyfillCandidate
    );
}
