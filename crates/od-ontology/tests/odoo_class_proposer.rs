//! The `account.move` class proposals over the pinned ruff ore, and the gates
//! that keep the crosswalk from losing what the ore says or inventing what it
//! does not.
//!
//! `ODOO_SRC=<odoo checkout at 9cd6f090>` additionally regenerates the ore from
//! source and compares it byte for byte; `REQUIRE_SOURCES=1` turns a missing
//! `ODOO_SRC` into a failure instead of a skip.

use std::collections::BTreeMap;

use od_ontology::class_proposer::{propose, ProposerConfig};
use od_ontology::odoo_class_proposals::{
    check_rows_keep_emitters, config, crosswalk_of, render, MODEL, ORACLE_TRACE,
};
use od_ontology::ore_crosswalk::{crosswalk, EmitVia, InheritKind, Known, SlagReason};
use od_ontology::pinned_ore::{
    self, ODOO_REV, ORE_NDJSON, ORE_PROVENANCE, SOURCE_FILE, SOURCE_SHA256,
};
use ruff_spo_triplet::Triple;
use sha2::{Digest, Sha256};

const PROPOSALS: &str = include_str!("../../../data/account_move.9cd6f090.proposals.json");

fn ore() -> Vec<Triple> {
    pinned_ore::committed().expect("the committed ore parses")
}

fn without(triples: &[Triple], s: &str, p: &str, o: &str) -> Vec<Triple> {
    let kept: Vec<Triple> = triples
        .iter()
        .filter(|t| !(t.s == s && t.p == p && t.o == o))
        .cloned()
        .collect();
    assert_eq!(
        kept.len() + 1,
        triples.len(),
        "the triple to remove is in the ore exactly once"
    );
    kept
}

fn triple(s: &str, p: &str, o: &str) -> Triple {
    Triple {
        s: s.into(),
        p: p.into(),
        o: o.into(),
        f: 0.95,
        c: 0.9,
    }
}

#[test]
fn the_committed_proposals_are_current() {
    let fresh = render(ORE_NDJSON, ORE_PROVENANCE).expect("render");
    assert_eq!(
        fresh, PROPOSALS,
        "data/account_move.9cd6f090.proposals.json is stale: run od-ore-harvest"
    );
}

#[test]
fn the_committed_ore_is_the_harvest_of_the_pinned_source() {
    let provenance: serde_json::Value = serde_json::from_str(ORE_PROVENANCE).unwrap();
    assert_eq!(provenance["source_commit"], ODOO_REV);
    assert_eq!(provenance["file_sha256"], SOURCE_SHA256);
    assert_eq!(provenance["triples"], ore().len());
    let Ok(src) = std::env::var("ODOO_SRC") else {
        assert!(
            std::env::var("REQUIRE_SOURCES").as_deref() != Ok("1"),
            "REQUIRE_SOURCES=1 but ODOO_SRC is not set"
        );
        eprintln!("SKIP: ODOO_SRC not set; the ore was not regenerated from source");
        return;
    };
    let bytes = std::fs::read(std::path::Path::new(&src).join(SOURCE_FILE)).expect("source file");
    assert_eq!(
        format!("{:x}", Sha256::digest(&bytes)),
        SOURCE_SHA256,
        "ODOO_SRC is not the pinned revision"
    );
    let fresh = pinned_ore::to_ndjson(&pinned_ore::harvest(&String::from_utf8(bytes).unwrap()));
    assert_eq!(
        fresh, ORE_NDJSON,
        "ruff's harvest of the pinned file changed: run od-ore-harvest"
    );
}

#[test]
fn every_emitter_of_currency_id_reaches_the_proposals() {
    let cw = crosswalk_of(ORE_NDJSON).unwrap();
    let currency = cw.facts.iter().find(|f| f.field == "currency_id").unwrap();
    let methods: Vec<(&str, EmitVia)> = currency
        .emitters
        .iter()
        .map(|e| (e.method.as_str(), e.via))
        .collect();
    assert_eq!(
        methods,
        [
            ("_compute_currency_id", EmitVia::EmittedBy),
            ("_compute_currency_id", EmitVia::WritesField),
            ("_onchange_invoice_vendor_bill", EmitVia::WritesField),
            ("action_switch_move_type", EmitVia::WritesField),
        ]
    );
    let proposals: serde_json::Value = serde_json::from_str(PROPOSALS).unwrap();
    check_rows_keep_emitters(&cw, &proposals).unwrap();
    assert!(cw.coverage.multi_emitter_fields > 0);
}

#[test]
fn a_projection_that_drops_one_emitter_is_rejected() {
    let cw = crosswalk_of(ORE_NDJSON).unwrap();
    let mut proposals: serde_json::Value = serde_json::from_str(PROPOSALS).unwrap();
    let row = proposals["rows"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["label"] == "account_move.currency_id")
        .unwrap();
    row["emitter"]
        .as_array_mut()
        .unwrap()
        .retain(|e| e != "writes_field:_onchange_invoice_vendor_bill");
    let err = check_rows_keep_emitters(&cw, &proposals).unwrap_err();
    assert!(err.contains("account_move.currency_id"), "{err}");
}

#[test]
fn an_emitter_dropped_from_the_ore_disappears_from_the_crosswalk() {
    let ore = ore();
    let cut = without(
        &ore,
        "odoo:account_move._onchange_invoice_vendor_bill",
        "writes_field",
        "odoo:account_move.currency_id",
    );
    let full = crosswalk(&ore, MODEL, &BTreeMap::new()).unwrap();
    let less = crosswalk(&cut, MODEL, &BTreeMap::new()).unwrap();
    assert_eq!(less.coverage.emitters_kept + 1, full.coverage.emitters_kept);
    // The committed proposals keep the onchange emitter, so they no longer match
    // the cut crosswalk: the check notices the loss in either direction.
    let proposals: serde_json::Value = serde_json::from_str(PROPOSALS).unwrap();
    assert!(check_rows_keep_emitters(&less, &proposals).is_err());
}

#[test]
fn the_proposer_refuses_rows_that_lost_an_emitter() {
    let mut cw = crosswalk_of(ORE_NDJSON).unwrap();
    let currency = cw
        .facts
        .iter_mut()
        .find(|f| f.field == "currency_id")
        .unwrap();
    currency.emitters.pop();
    let err = propose(&cw, &config(), None).unwrap_err();
    assert!(err.contains("emitter values in rows"), "{err}");
}

#[test]
fn inheritance_kind_stays_unknown_without_a_witness_and_distinct_with_one() {
    let ore = ore();
    let cw = crosswalk(&ore, MODEL, &BTreeMap::new()).unwrap();
    assert_eq!(cw.inherit_edges.len(), 6);
    assert!(cw
        .inherit_edges
        .iter()
        .all(|e| e.kind == InheritKind::Unknown && e.inherits_methods().is_none()));
    assert_eq!(
        cw.slag
            .iter()
            .filter(|s| s.reason == SlagReason::InheritKindNotWitnessed)
            .count(),
        6
    );

    // Two bases with the same coarse triple shape but different declarations.
    let witness = BTreeMap::from([
        ("portal_mixin".to_string(), InheritKind::Inherit),
        ("sequence_mixin".to_string(), InheritKind::Inherits),
    ]);
    let cw = crosswalk(&ore, MODEL, &witness).unwrap();
    let kind = |base: &str| cw.inherit_edges.iter().find(|e| e.base == base).unwrap();
    assert_eq!(kind("portal_mixin").inherits_methods(), Some(true));
    assert_eq!(kind("sequence_mixin").inherits_methods(), Some(false));
    assert_ne!(kind("portal_mixin").kind, kind("sequence_mixin").kind);
    assert_eq!(kind("mail_activity_mixin").kind, InheritKind::Unknown);
    assert_eq!(
        cw.slag
            .iter()
            .filter(|s| s.reason == SlagReason::InheritKindNotWitnessed)
            .count(),
        4
    );
}

#[test]
fn the_posting_call_is_slag_the_state_write_is_harvested_and_the_check_binds() {
    let ore = ore();
    let cw = crosswalk(&ore, MODEL, &BTreeMap::new()).unwrap();
    let call = cw
        .slag
        .iter()
        .find(|s| s.reason == SlagReason::CallNotEmitted)
        .expect("action_post -> _post is not in the ore");
    assert_eq!(call.source_lines, Some("6230-6251"));
    // ruff emitted the attribute access as a read, not as a call.
    assert_eq!(
        call.near_miss,
        ["odoo:account_move.action_post reads_field odoo:account_move._post"]
    );
    // ruff harvests `to_post.write({'state': 'posted', ...})` in `_post`:
    // `to_post |= partial.exchange_move_id` keeps `to_post` the own
    // recordset, so the posting write is in the ore and state has `_post` as
    // an emitter.
    assert!(!cw
        .slag
        .iter()
        .any(|s| s.reason == SlagReason::WriteNotEmitted));
    let state = cw.facts.iter().find(|f| f.field == "state").unwrap();
    assert!(state.emitters.iter().any(|e| e.method == "_post"));

    // The check binds: without that write the demand is slag again.
    let without: Vec<_> = ore
        .iter()
        .filter(|t| {
            !(t.s == "odoo:account_move._post"
                && t.p == "writes_field"
                && t.o == "odoo:account_move.state")
        })
        .cloned()
        .collect();
    let cw = crosswalk(&without, MODEL, &BTreeMap::new()).unwrap();
    assert!(cw
        .slag
        .iter()
        .any(|s| s.reason == SlagReason::WriteNotEmitted));

    // An ore that also holds the call has no posting slag item.
    let mut fixed = ore.clone();
    fixed.push(triple(
        "odoo:account_move.action_post",
        "calls",
        "self._post",
    ));
    let cw = crosswalk(&fixed, MODEL, &BTreeMap::new()).unwrap();
    assert!(!cw.slag.iter().any(|s| matches!(
        s.reason,
        SlagReason::CallNotEmitted | SlagReason::WriteNotEmitted
    )));
}

#[test]
fn facts_the_ore_does_not_hold_are_never_known_negatives() {
    let cw = crosswalk_of(ORE_NDJSON).unwrap();
    assert!(cw
        .facts
        .iter()
        .all(|f| f.permission == Known::NotHarvested && f.guard == Known::NotHarvested));
    for reason in [
        SlagReason::PermissionNotHarvested,
        SlagReason::GuardNotHarvested,
        SlagReason::TriggerNotHarvested,
        SlagReason::EffectOrderNotHarvested,
    ] {
        assert!(cw.slag.iter().any(|s| s.reason == reason), "{reason:?}");
    }
    let p = propose(&cw, &config(), None).unwrap();
    assert_eq!(p.coverage.permission_not_harvested, p.coverage.rows);
    assert_eq!(p.coverage.guard_not_harvested, p.coverage.rows);
    assert!(p
        .proposals
        .iter()
        .all(|p| p.witness.feature != "permission" && p.witness.feature != "guard"));
    assert!(p
        .rows
        .iter()
        .all(|r| r.permission == Known::NotHarvested && r.guard == Known::NotHarvested));
}

#[test]
fn a_known_permission_can_group_rows_so_not_harvested_is_not_a_stand_in() {
    // The guard on the test above is only meaningful if a known permission
    // would produce a proposal: give two fields the same groups and check.
    let mut cw = crosswalk_of(ORE_NDJSON).unwrap();
    for f in cw
        .facts
        .iter_mut()
        .filter(|f| f.field == "state" || f.field == "name")
    {
        f.permission = Known::Known(vec!["account.group_account_invoice".into()]);
    }
    let p = propose(&cw, &config(), None).unwrap();
    let perm: Vec<_> = p
        .proposals
        .iter()
        .filter(|p| p.witness.feature == "permission")
        .collect();
    assert_eq!(perm.len(), 1);
    assert_eq!(perm[0].members, ["account_move.name", "account_move.state"]);
    // The rows behind the proposal show the known permission, not "not harvested".
    for label in ["account_move.name", "account_move.state"] {
        let row = p.rows.iter().find(|r| r.label == label).unwrap();
        assert_eq!(
            row.permission,
            Known::Known(vec!["account.group_account_invoice".to_string()])
        );
    }
}

#[test]
fn the_oracle_covers_two_fields_and_no_proposal_holds_both() {
    let cw = crosswalk_of(ORE_NDJSON).unwrap();
    let p = propose(&cw, &config(), Some(("trace", ORACLE_TRACE))).unwrap();
    let oracle = p.coverage.oracle.as_ref().unwrap();
    assert_eq!(oracle.fields_observed, ["name", "state"]);
    assert_eq!(oracle.cases, 53);
    assert!(p.proposals.iter().all(|p| p.truth.is_none()));
    assert!(p
        .proposals
        .iter()
        .all(|p| p.oracle.as_ref().unwrap().verdict() == "not covered"));
}

#[test]
fn the_oracle_gives_truth_when_a_proposal_holds_observed_fields() {
    // Can-fire check for the oracle: a proposal whose members are both
    // observed gets a truth from the trace, and a trace where they diverge
    // reports the divergence.
    let mut cw = crosswalk_of(ORE_NDJSON).unwrap();
    for f in cw
        .facts
        .iter_mut()
        .filter(|f| f.field == "state" || f.field == "name")
    {
        f.permission = Known::Known(vec!["g".into()]);
    }
    let p = propose(&cw, &config(), Some(("trace", ORACLE_TRACE))).unwrap();
    let perm = p
        .proposals
        .iter()
        .find(|p| p.witness.feature == "permission")
        .unwrap();
    assert_eq!(perm.oracle.as_ref().unwrap().verdict(), "co-varies");
    // name is listed only where numbered flipped (20 of 53 cases), so only those
    // cases list two members.
    let e = perm.evidence.as_ref().unwrap();
    assert_eq!((e.cooccur, e.antecedent_count, e.window), (20, 20, 53));

    let diverging = r#"{"cases":[{"contract":"account_move","name":"x","changed":{"state":true,"name":false}}]}"#;
    let p = propose(&cw, &config(), Some(("synthetic", diverging))).unwrap();
    let perm = p
        .proposals
        .iter()
        .find(|p| p.witness.feature == "permission")
        .unwrap();
    assert_eq!(perm.oracle.as_ref().unwrap().verdict(), "diverges");
}

#[test]
fn placement_accounts_for_every_row() {
    let proposals: serde_json::Value = serde_json::from_str(PROPOSALS).unwrap();
    let m = &proposals["models"][0];
    assert_eq!(
        m["rows"].as_u64().unwrap(),
        m["clustered"].as_u64().unwrap() + m["unclustered"].as_array().unwrap().len() as u64
    );
    assert_eq!(proposals["applied"], false);
    let _ = ProposerConfig {
        min_support: 2,
        k: 1,
    };
}

#[test]
fn render_refuses_provenance_from_another_odoo_revision() {
    let mut provenance: serde_json::Value = serde_json::from_str(ORE_PROVENANCE).unwrap();
    provenance["source_commit"] = "21215b1cd18c7e326aaff1bd6d71967bb67a5abc".into();
    let err = render(ORE_NDJSON, &provenance.to_string()).unwrap_err();
    assert!(err.contains("source_commit"), "{err}");
}

#[test]
fn the_emitter_check_refuses_malformed_rows() {
    let cw = crosswalk_of(ORE_NDJSON).unwrap();
    let committed: serde_json::Value = serde_json::from_str(PROPOSALS).unwrap();
    let currency = |p: &mut serde_json::Value| -> usize {
        p["rows"]
            .as_array()
            .unwrap()
            .iter()
            .position(|r| r["label"] == "account_move.currency_id")
            .unwrap()
    };

    // A non-string emitter beside the right ones.
    let mut p = committed.clone();
    let at = currency(&mut p);
    p["rows"][at]["emitter"]
        .as_array_mut()
        .unwrap()
        .push(42.into());
    let err = check_rows_keep_emitters(&cw, &p).unwrap_err();
    assert!(err.contains("not a string"), "{err}");

    // A second row for the field, whose earlier copy is wrong.
    let mut p = committed;
    let at = currency(&mut p);
    let mut wrong = p["rows"][at].clone();
    wrong["emitter"] = serde_json::json!([]);
    p["rows"].as_array_mut().unwrap().insert(at, wrong);
    let err = check_rows_keep_emitters(&cw, &p).unwrap_err();
    assert!(err.contains("two rows"), "{err}");
}

#[test]
fn posting_demands_apply_to_account_move_only() {
    let ore = vec![
        triple("odoo:res_partner", "has_field", "odoo:res_partner.name"),
        triple("odoo:res_partner", "rdf:type", "ogit:Entity"),
    ];
    let cw = crosswalk(&ore, "res_partner", &BTreeMap::new()).unwrap();
    assert!(!cw.slag.iter().any(|s| matches!(
        s.reason,
        SlagReason::CallNotEmitted | SlagReason::WriteNotEmitted
    )));
    // The model-independent gaps stay.
    assert!(cw
        .slag
        .iter()
        .any(|s| s.reason == SlagReason::PermissionNotHarvested));
}
