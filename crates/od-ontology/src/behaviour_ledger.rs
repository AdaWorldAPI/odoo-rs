//! Behavioural conservation ledger of `account.move` (G5b).
//!
//! Every declared method gets exactly one mapping onto the native contracts,
//! so no method disappears silently:
//!
//! - [`Mapping::Gate`]: OGAR's shared [`EffectClass`] (EXO-289) decides a
//!   class that must go through the gate (`commit_via`, as an
//!   `ActionInvocation`). The contract exists.
//! - [`Mapping::PolyfillCandidate`]: the method only reads. A query or derived
//!   value may be a DT64 `MethodBinding` with F000 effects (EXO-289, row 1),
//!   but admission needs a verdict over the lowered body, which this crate
//!   does not compute. Candidate, not admitted.
//! - [`Mapping::MissingContract`]: a compute that assigns
//!   ([`EffectClass::FieldTransform`]). F000 refuses it, and the derived-value
//!   lowering path EXO-289 calls for does not exist yet.
//! - [`Mapping::MissingEvidence`]: [`EffectClass::Unresolved`]; the reason is
//!   kept as a [`Gap`].
//!
//! Classification is OGAR's [`classify`] over the [`ActionDef`]s that OGAR's
//! own lift (`compile_source`) produces from the pinned source
//! (`crates/od-ontology/data/account_move.9cd6f090.py`, the file the pinned
//! ore was harvested from; kept outside the workspace `data/` that the
//! navigation harvest scans). The gap split uses the per-method census
//! ([`crate::method_census`]). Nothing here registers a binding or executes
//! anything.
//!
//! [`ActionDef`]: ogar_vocab::ActionDef

use std::collections::{BTreeMap, BTreeSet};

use ogar_vocab::effect_class::{classify, EffectClass};

use crate::method_census::{self, MethodFacts};

/// The pinned `addons/account/models/account_move.py` at Odoo `9cd6f090`.
pub const PINNED_SOURCE: &str = include_str!("../data/account_move.9cd6f090.py");

/// Why an unresolved method cannot be mapped yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gap {
    /// It has a trigger (`@api.depends` / `@api.onchange`) but no captured
    /// write: the producer did not see the assignment.
    WriteNotCaptured,
    /// It only calls methods of the model, and some callee (transitively) has
    /// an effectful class. Its own def carries no effect.
    DelegatesToEffect,
    /// It only calls methods of the model, none of them known to be effectful.
    DelegatesNoEffect,
    /// Nothing beyond its declaration.
    NoEvidence,
}

/// How one method maps onto the native contracts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mapping {
    /// Decided class, handed to the gate.
    Gate(EffectClass),
    /// Reads only: an F000 query candidate, not admitted.
    PolyfillCandidate,
    /// A compute that assigns: needs the derived-value lowering path.
    MissingContract,
    /// Not decidable from the evidence.
    MissingEvidence(Gap),
}

/// One method's row: OGAR's class and the mapping derived from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// OGAR's effect class for the method's `ActionDef`.
    pub class: EffectClass,
    /// The mapping onto the native contracts.
    pub mapping: Mapping,
}

/// Builds the ledger, one row per declared method of `account.move`.
///
/// # Panics
///
/// If OGAR's lift of the committed pinned source yields no `account_move`
/// class (a defect in committed data, guarded by the tests).
#[must_use]
pub fn ledger() -> BTreeMap<String, Row> {
    let compiled = crate::compile_source(PINNED_SOURCE);
    let am = compiled
        .iter()
        .find(|c| c.class.name == "account_move")
        .expect("the pinned source lifts account_move");
    let census = method_census::census();
    let classes: BTreeMap<&str, EffectClass> = am
        .actions
        .iter()
        .map(|a| (a.predicate.as_str(), classify(a)))
        .collect();

    am.actions
        .iter()
        .map(|a| {
            let class = classes[a.predicate.as_str()];
            let mapping = match class {
                EffectClass::FieldTransform => Mapping::MissingContract,
                EffectClass::Unresolved => unresolved(
                    a.kausal.is_some(),
                    census.get(&a.predicate),
                    &census,
                    &classes,
                ),
                decided => Mapping::Gate(decided),
            };
            (a.predicate.clone(), Row { class, mapping })
        })
        .collect()
}

fn unresolved(
    has_trigger: bool,
    facts: Option<&MethodFacts>,
    census: &BTreeMap<String, MethodFacts>,
    classes: &BTreeMap<&str, EffectClass>,
) -> Mapping {
    let Some(m) = facts else {
        return Mapping::MissingEvidence(Gap::NoEvidence);
    };
    if has_trigger {
        return Mapping::MissingEvidence(Gap::WriteNotCaptured);
    }
    if !m.calls.is_empty() {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut stack: Vec<&str> = m.calls.iter().map(String::as_str).collect();
        while let Some(c) = stack.pop() {
            if !seen.insert(c) {
                continue;
            }
            if classes.get(c).is_some_and(|k| k.is_effectful()) {
                return Mapping::MissingEvidence(Gap::DelegatesToEffect);
            }
            if let Some(f) = census.get(c) {
                stack.extend(f.calls.iter().map(String::as_str));
            }
        }
        return Mapping::MissingEvidence(Gap::DelegatesNoEffect);
    }
    if m.reads.is_empty() {
        Mapping::MissingEvidence(Gap::NoEvidence)
    } else {
        Mapping::PolyfillCandidate
    }
}
