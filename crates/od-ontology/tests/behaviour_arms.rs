//! The `F###` behaviour vocabulary (G5d): the committed arm ledger is frozen
//! at compile time and extended only by appending. What registers on these
//! arms is `tests/dt64_census.rs`.

use std::collections::BTreeSet;

use od_ontology::behaviour_arms::{self, LEDGER_TSV};
use ogar_vocab::arm_ledger::CONSUMER_ARM_FIRST;

/// The committed file is exactly the committed lines plus every lifted
/// identity it lacks. `OD_ARMS_WRITE=1` appends them.
///
/// FAILS IF a lifted method has no line, or a line is removed (regeneration
/// appends it again). An edited or reordered line regenerates as committed;
/// `the_frozen_prefix_never_changes` catches that.
#[test]
fn the_committed_arm_ledger_is_current() {
    let text = behaviour_arms::render(&behaviour_arms::regenerated());
    if std::env::var_os("OD_ARMS_WRITE").is_some() {
        let root = env!("CARGO_MANIFEST_DIR");
        std::fs::write(format!("{root}/data/account_move.arms.tsv"), &text).unwrap();
        return;
    }
    assert_eq!(LEDGER_TSV, text, "run with OD_ARMS_WRITE=1 to append");
}

/// OGAR accepts the ledger: each identity once, every arm in the consumer range
/// and once on its class. The lines until 2026-12-30 have each the next arm, with
/// no gap; those after them the first that is free on their class. The first line is the hot-plug table's `action_post` at
/// `0xF800`, then the 360 lifted `account_move` defs in source order, then the
/// methods that `od-invoice` has compiled (`tests/behaviour.rs` there).
#[test]
fn the_ledger_is_valid() {
    behaviour_arms::arms()
        .validate()
        .expect("OGAR accepts the ledger");
    let entries = behaviour_arms::entries();
    assert_eq!(entries.len(), 3547);
    assert_eq!(
        entries[0],
        (
            "ogit-erp/commercial_document::action_def::action_post".to_string(),
            0xF800
        )
    );
    for (i, (_, arm)) in entries[..1484].iter().enumerate() {
        assert_eq!(usize::from(*arm), usize::from(CONSUMER_ARM_FIRST) + i);
    }
    let lifted: BTreeSet<String> = behaviour_arms::lift_identities().into_iter().collect();
    let ledger: BTreeSet<String> = entries[1..361].iter().map(|(i, _)| i.clone()).collect();
    assert_eq!(lifted, ledger);
    assert_eq!(
        behaviour_arms::arm_of("account_move::action_def::_post"),
        Some(0xF8ED)
    );
}

/// Appending after a method disappears from the lift keeps its line and does
/// not hand its arm out again.
#[test]
fn a_method_leaving_the_lift_keeps_its_arm() {
    let entries = behaviour_arms::entries();
    let mut wanted: Vec<String> = entries[1..].iter().map(|(i, _)| i.clone()).collect();
    let gone = wanted.remove(5);
    wanted.push("account_move::action_def::_a_new_method".to_string());
    let out = behaviour_arms::extend(&entries, &wanted);
    assert_eq!(out[..entries.len()], entries[..]);
    assert!(out.iter().any(|(i, _)| *i == gone));
    assert_eq!(
        out.last().unwrap(),
        &(
            "account_move::action_def::_a_new_method".to_string(),
            0xF970
        )
    );
}

/// The first 361 arms, as committed on 2026-12-15, are frozen: an append
/// keeps them byte-identical, so this digest holds for every later ledger.
///
/// FAILS IF any of those lines is edited, removed, renumbered or reordered.
#[test]
fn the_frozen_prefix_never_changes() {
    use sha2::{Digest, Sha256};
    let frozen = behaviour_arms::render(&behaviour_arms::entries()[..361]);
    // The comment above them may change; the digest is of the one there was.
    let lines = frozen.split_inclusive('\n').filter(|l| !l.starts_with('#'));
    let frozen: String = std::iter::once(COMMENT_THEN).chain(lines).collect();
    let digest = format!("{:x}", Sha256::digest(frozen.as_bytes()));
    assert_eq!(digest, FROZEN_PREFIX_SHA256);
}

const COMMENT_THEN: &str = "\
# od-ontology behaviour arm ledger, append-only. One line per behaviour:
# identity<TAB>arm. Never edit, remove or reorder a line; new lines are
# appended by `OD_ARMS_WRITE=1 cargo test -p od-ontology --test behaviour_arms`.
";
const FROZEN_PREFIX_SHA256: &str =
    "303cfa8fe5580ae3003446b58f34505af2e674502b8fb33b5cf9a88312dc4cc4";
