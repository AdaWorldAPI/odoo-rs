//! The `account.move` class proposals: committed ore → crosswalk → proposer.
//!
//! Inputs, all committed and all at Odoo `9cd6f090`:
//!
//! - the ruff ore of `addons/account/models/account_move.py`
//!   ([`crate::pinned_ore`]);
//! - the oracle trace `data/account_move.posting.oracle.json`, derived from the
//!   erp-rs posting observations by `scripts/oracle_from_erp_rs.py`. It lists,
//!   for every recorded step after the first, which observed `account.move`
//!   fields changed.
//!
//! The output is inert: proposals, the rows behind them, the inheritance edges
//! with their declaration kind, and the typed slag. It names no classid,
//! registers nothing in DT64 and generates no Rust.

use std::collections::BTreeMap;

use crate::class_proposer::{propose, ProposerConfig};
use crate::ore_crosswalk::{crosswalk_with_closure, Emitter, OreCrosswalk};
use crate::pinned_ore::ODOO_REV;

/// The model the proposals are for.
pub const MODEL: &str = "account_move";

/// The oracle trace, derived from erp-rs observations.
pub const ORACLE_TRACE: &str = include_str!("../../../data/account_move.posting.oracle.json");

/// The proposer parameters: the same as the Zammad and `OpenProject` runs.
#[must_use]
pub fn config() -> ProposerConfig {
    ProposerConfig {
        min_support: 2,
        k: 1,
    }
}

/// The crosswalk of the given ore with the committed closure
/// ([`crate::closure::committed`]): reads resolve against the model's
/// extensions, bases, `base` extensions and `BaseModel`, and the declaration
/// kind of each base comes from the model's class body.
///
/// # Errors
///
/// When the ore or the committed closure does not parse, or the ore declares
/// no field of [`MODEL`].
pub fn crosswalk_of(ore_ndjson: &str) -> Result<OreCrosswalk, String> {
    crosswalk_with(ore_ndjson, crate::closure::CLOSURE_JSON)
}

/// [`crosswalk_of`] with the closure given as JSON instead of the committed
/// one, so a harvest that has just written a new closure renders with it.
///
/// # Errors
///
/// As [`crosswalk_of`], for the given closure.
pub fn crosswalk_with(ore_ndjson: &str, closure_json: &str) -> Result<OreCrosswalk, String> {
    let triples = ruff_spo_triplet::from_ndjson(ore_ndjson).map_err(|e| e.to_string())?;
    let closure: crate::closure::Closure =
        serde_json::from_str(closure_json).map_err(|e| format!("closure: {e}"))?;
    crosswalk_with_closure(&triples, MODEL, &closure)
}

/// The committed proposals file's content for the given ore and its
/// provenance JSON (the committed pair is [`crate::pinned_ore::ORE_NDJSON`] and
/// [`crate::pinned_ore::ORE_PROVENANCE`]).
///
/// # Errors
///
/// When the ore, the provenance or the trace does not parse, or a proposer
/// count identity fails.
pub fn render(ore_ndjson: &str, ore_provenance: &str) -> Result<String, String> {
    render_with(ore_ndjson, ore_provenance, crate::closure::CLOSURE_JSON)
}

/// [`render`] with the closure given as JSON instead of the committed one.
///
/// # Errors
///
/// As [`render`], and when the closure does not parse.
pub fn render_with(
    ore_ndjson: &str,
    ore_provenance: &str,
    closure_json: &str,
) -> Result<String, String> {
    let ore: serde_json::Value = serde_json::from_str(ore_provenance).map_err(|e| e.to_string())?;
    let trace: serde_json::Value = serde_json::from_str(ORACLE_TRACE).map_err(|e| e.to_string())?;
    // The report joins the ore and the observations; both must name the pinned
    // Odoo revision, or the proposals would mix two sources.
    for (what, commit) in [
        ("ore provenance source_commit", &ore["source_commit"]),
        (
            "oracle provenance odoo_commit",
            &trace["provenance"]["odoo_commit"],
        ),
    ] {
        if commit.as_str() != Some(ODOO_REV) {
            return Err(format!("{what} is {commit}, expected {ODOO_REV}"));
        }
    }
    let cw = crosswalk_with(ore_ndjson, closure_json)?;
    let proposals = propose(
        &cw,
        &config(),
        Some(("data/account_move.posting.oracle.json", ORACLE_TRACE)),
    )?;
    let provenance = serde_json::json!({
        "ore": ore,
        "oracle": trace["provenance"],
    });
    let mut json = proposals.to_json(&provenance);
    json["crosswalk"] = serde_json::json!({
        "coverage": cw.coverage,
        "inherit_edges": cw.inherit_edges,
        "slag": cw.slag,
    });
    Ok(serde_json::to_string_pretty(&sorted(json)).map_err(|e| e.to_string())? + "\n")
}

/// `value` with every object's keys in sorted order, so the rendered file does
/// not depend on whether a build enables `serde_json`'s `preserve_order`
/// (dev-dependencies do, the binary does not).
fn sorted(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let ordered: BTreeMap<String, serde_json::Value> =
                map.into_iter().map(|(k, v)| (k, sorted(v))).collect();
            serde_json::Value::Object(ordered.into_iter().collect())
        }
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.into_iter().map(sorted).collect())
        }
        other => other,
    }
}

/// Checks that a proposals file keeps every emitter the crosswalk holds: for
/// each field, the `emitter` values of its row equal the crosswalk's emitters,
/// and every field has a row.
///
/// # Errors
///
/// Names the first field whose emitters differ or that has no row, a row
/// without a label or emitter array, an emitter that is not a string, and a
/// label that appears twice.
pub fn check_rows_keep_emitters(
    cw: &OreCrosswalk,
    proposals: &serde_json::Value,
) -> Result<(), String> {
    let rows = proposals["rows"]
        .as_array()
        .ok_or("the proposals have no rows table")?;
    let mut by_label: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for r in rows {
        let label = r["label"].as_str().ok_or("a row has no label")?;
        let emitters = r["emitter"]
            .as_array()
            .ok_or_else(|| format!("{label}: no emitter array"))?
            .iter()
            .map(|e| {
                e.as_str()
                    .ok_or_else(|| format!("{label}: emitter {e} is not a string"))
            })
            .collect::<Result<Vec<&str>, String>>()?;
        if by_label.insert(label, emitters).is_some() {
            return Err(format!("{label}: two rows"));
        }
    }
    for fact in &cw.facts {
        let label = format!("{}.{}", fact.model, fact.field);
        let expected: Vec<String> = fact.emitters.iter().map(Emitter::witness).collect();
        let Some(found) = by_label.get(label.as_str()) else {
            return Err(format!("{label}: no row"));
        };
        if *found != expected.iter().map(String::as_str).collect::<Vec<_>>() {
            return Err(format!("{label}: emitters {found:?} != {expected:?}"));
        }
    }
    Ok(())
}
