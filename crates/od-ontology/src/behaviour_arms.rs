//! The `F###` behaviour vocabulary of this consumer: frozen at compile time,
//! extended only by appending.
//!
//! A behaviour registers in DT64 at `class :: arm`. The arm, the right half,
//! comes from a ledger line `identity -> arm` and never from a computation
//! (`ogar_vocab::arm_ledger`). This consumer's lines live in
//! `data/account_move.arms.tsv`, which is compiled in with `include_str!`: the
//! vocabulary a build knows is the file it was built from.
//!
//! # Append-only
//!
//! A line is never edited, removed, renumbered or reordered. A behaviour the
//! file does not hold yet gets the first arm that is free on its class. A method
//! that disappears from a later Odoo pin keeps its line, and its arm is never
//! handed out again on that class. [`extend`] is the only writer. [`regenerated`] is the
//! committed lines unchanged, then every identity of OGAR's lift that is
//! missing, in the lift's order. The test `the_committed_arm_ledger_is_current`
//! checks that the committed file is exactly that, and `OD_ARMS_WRITE=1`
//! rewrites it. `crates/od-invoice/tests/behaviour.rs` does the same for the
//! methods that are compiled, of every model with a classid.
//!
//! # Range
//!
//! Consumer arms are `0xF800..=0xFFFF` ([`CONSUMER_ARM_FIRST`] to
//! [`CONSUMER_ARM_LAST`]); OGAR assigns the lower half. An arm is unique on its
//! class (`ogar_vocab::arm_ledger`), so each class has these 2,048. Until
//! 2026-12-30 it was unique in the ledger, and the lines of that time still are.
//!
//! What a model has from `BaseModel` has one line, `base::action_def::...`, and
//! stands on every class that does not override it. So no class has the arm of
//! one of these for something else. An arm never goes without its class: each
//! left half is an address space of its own, and an arm alone would be one of
//! `0xFFFF`, which is lance-graph's.
//!
//! # What an arm does not say
//!
//! An arm is an address, not an admission. Whether a behaviour registers in
//! DT64, and with which effects, is decided at registration
//! (`ogar_action_handler::dt64::register_defs_with_arms`): every def either
//! registers or is refused under a named reason, and the refusals are the
//! slag of the behavioural furnace.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use ogar_vocab::arm_ledger::{owner, ConsumerArms, CONSUMER_ARM_FIRST, CONSUMER_ARM_LAST};

use ogar_vocab::ports::{OdooPort, PortSpec};

use crate::behaviour_ledger::PINNED_SOURCE;

/// The committed ledger.
pub const LEDGER_TSV: &str = include_str!("../data/account_move.arms.tsv");

/// The lines of [`LEDGER_TSV`], in file order.
///
/// # Panics
///
/// If a line is not `identity<TAB>0x####` (a defect in committed data,
/// guarded by the tests).
#[must_use]
pub fn entries() -> Vec<(String, u16)> {
    parse(LEDGER_TSV)
}

/// [`entries`] as the ledger OGAR's DT64 registration takes.
#[must_use]
pub fn arms() -> ConsumerArms {
    entries()
        .iter()
        .fold(ConsumerArms::new(), |arms, (id, arm)| arms.with(id, *arm))
}

/// The arm of `identity`, if the ledger holds it.
#[must_use]
pub fn arm_of(identity: &str) -> Option<u16> {
    entries()
        .into_iter()
        .find(|(id, _)| id == identity)
        .map(|(_, arm)| arm)
}

/// The identities of `account_move`'s defs in OGAR's lift of the pinned
/// source, in the lift's order.
///
/// # Panics
///
/// If the lift yields no `account_move` class.
#[must_use]
pub fn lift_identities() -> Vec<String> {
    crate::compile_source(PINNED_SOURCE)
        .into_iter()
        .find(|c| c.class.name == "account_move")
        .expect("the pinned source lifts account_move")
        .actions
        .into_iter()
        .map(|a| a.identity)
        .collect()
}

/// The owner of what every model has.
const BASE: &str = "base";

/// Whose arms the behaviours of an owner share.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum On<'a> {
    /// Those of a class, which several models can have.
    Class(u16),
    /// Every class has them.
    Every,
    /// The owner has no class.
    Own(&'a str),
}

fn on(identity: &str) -> On<'_> {
    let of = owner(identity);
    let class = match of.rsplit_once('/') {
        Some((_, concept)) => ogar_vocab::canonical_concept_id(concept),
        None => {
            let models = OdooPort::aliases().iter();
            let mut named = models.filter(|(model, _)| model.replace('.', "_") == of);
            named.next().map(|(_, class)| *class)
        }
    };
    match class {
        _ if of == BASE => On::Every,
        Some(class) => On::Class(class),
        None => On::Own(of),
    }
}

/// The ledger as it must be: `committed` unchanged, then every identity of
/// `wanted` it lacks, in `wanted`'s order, each on the first arm that nothing on its
/// class has.
///
/// # Panics
///
/// If a class has no arm left.
#[must_use]
pub fn extend(committed: &[(String, u16)], wanted: &[String]) -> Vec<(String, u16)> {
    let mut out = committed.to_vec();
    let mut known: BTreeSet<&str> = committed.iter().map(|(i, _)| i.as_str()).collect();
    let mut taken: BTreeMap<On, BTreeSet<u16>> = BTreeMap::new();
    for (id, arm) in committed {
        taken.entry(on(id)).or_default().insert(*arm);
    }
    for id in wanted {
        if known.insert(id) {
            let on = on(id);
            let is_free = |arm: &u16| {
                let mut others = taken
                    .iter()
                    .filter(|(other, _)| on == On::Every || **other == on || **other == On::Every);
                !others.any(|(_, arms)| arms.contains(arm))
            };
            let arm = (CONSUMER_ARM_FIRST..=CONSUMER_ARM_LAST).find(is_free);
            let arm = arm.unwrap_or_else(|| panic!("no arm is left for {id}"));
            taken.entry(on).or_default().insert(arm);
            out.push((id.clone(), arm));
        }
    }
    out
}

/// [`extend`] over the committed ledger and the lift.
#[must_use]
pub fn regenerated() -> Vec<(String, u16)> {
    extend(&entries(), &lift_identities())
}

/// The file text for `entries`.
#[must_use]
pub fn render(entries: &[(String, u16)]) -> String {
    let mut s = String::from(
        "# od-ontology behaviour arm ledger, append-only. One line per behaviour:\n\
         # identity<TAB>arm. Never edit, remove or reorder a line; new lines are\n\
         # appended by `OD_ARMS_WRITE=1 cargo test -p od-ontology --test behaviour_arms`\n\
         # for the lift of account.move, and with `-p od-invoice --test behaviour` for\n\
         # the compiled methods of every model with a classid.\n",
    );
    for (id, arm) in entries {
        writeln!(s, "{id}\t{arm:#06X}").expect("writing to a String");
    }
    s
}

fn parse(text: &str) -> Vec<(String, u16)> {
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (id, arm) = l.split_once('\t').expect("identity<TAB>arm");
            let arm = arm.strip_prefix("0x").expect("hex arm");
            let arm = u16::from_str_radix(arm, 16).expect("hex arm");
            (id.to_string(), arm)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(id: &str, arm: u16) -> (String, u16) {
        (id.to_string(), arm)
    }

    #[test]
    fn extend_appends_unknown_identities_and_keeps_every_committed_line() {
        let committed = vec![line("b", 0xF800), line("a", 0xF801)];
        let wanted = vec![
            "a".to_string(),
            "c".to_string(),
            "b".to_string(),
            "d".to_string(),
        ];
        assert_eq!(
            extend(&committed, &wanted),
            vec![
                line("b", 0xF800),
                line("a", 0xF801),
                line("c", 0xF802),
                line("d", 0xF803)
            ]
        );
    }

    #[test]
    fn a_retired_identity_keeps_its_arm_and_the_arm_is_not_reused() {
        let committed = vec![line("gone", 0xF800), line("kept", 0xF801)];
        let out = extend(&committed, &["kept".to_string(), "new".to_string()]);
        assert_eq!(out[0], line("gone", 0xF800));
        assert_eq!(out[2], line("new", 0xF802));
    }

    #[test]
    fn the_last_consumer_arm_is_assigned_and_the_next_one_refused() {
        let arms = CONSUMER_ARM_FIRST..CONSUMER_ARM_LAST;
        let committed: Vec<_> = arms.map(|arm| line(&format!("{arm}"), arm)).collect();
        let out = extend(&committed, &["b".to_string()]);
        assert_eq!(out.last(), Some(&line("b", CONSUMER_ARM_LAST)));
        let full = std::panic::catch_unwind(|| extend(&out, &["c".to_string()]));
        assert!(full.is_err());
    }

    /// Each class has its own arms, two models of one class share them, and what
    /// every model has takes one that no class has.
    #[test]
    fn an_arm_is_free_on_a_class() {
        let of = |model: &str, name: &str| format!("{model}::action_def::{name}");
        let committed = vec![
            line(&of("base", "read"), 0xF800),
            line(&of("product_template", "a"), 0xF801),
        ];
        let wanted = [
            of("res_company", "a"),
            of("res_company", "b"),
            of("product_product", "a"),
            of("base", "copy"),
            of("ogit-erp/operating_company", "c"),
        ];
        let arms: Vec<u16> = extend(&committed, &wanted)[2..]
            .iter()
            .map(|l| l.1)
            .collect();
        assert_eq!(arms, [0xF801, 0xF802, 0xF802, 0xF803, 0xF804]);
    }

    #[test]
    fn render_and_parse_round_trip() {
        let e = vec![line("x::action_def::y", 0xF80A)];
        assert_eq!(parse(&render(&e)), e);
    }
}
