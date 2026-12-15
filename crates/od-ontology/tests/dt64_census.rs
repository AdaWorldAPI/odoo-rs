//! DT64 census of `account.move`: every `ActionDef` `compile_source` lifts from
//! the pinned source, registered through OGAR's converter
//! (`ogar_action_handler::dt64::register_defs_with_arms`) as a method at
//! `account_move :: F###` in a lance-graph DT64 `BindStore`.
//!
//! The left half is the class Odoo's port gives `account_move`
//! (`od_ontology::concept_classid`, `0x0202`, canon `commercial_document`),
//! in a scratch store. OGAR keeps `commercial_document` free of capabilities
//! (`capability_registry::commercial_document_still_answers_no_capabilities`),
//! so this census does not settle which class Odoo's behaviour lands on; the
//! field basis, and so every conversion verdict, is the same for any left
//! half that reads `account_move`'s fields. Odoo's methods are not in OGAR's canonical arm
//! ledger; each identity takes its consumer arm from the committed,
//! append-only ledger `data/account_move.arms.tsv`
//! ([`od_ontology::behaviour_arms`]), never from its position here.
//!
//! The defs come from the pinned source committed in this crate
//! ([`od_ontology::behaviour_ledger::PINNED_SOURCE`], sha256-checked against
//! the ore provenance), so the census runs on every build.
//!
//! The census registers what converts and names every refusal; it asserts the
//! counts so a change in ruff, OGAR or the converter shows up here.

use std::collections::BTreeMap;

use lance_graph_contract::class_view::{ClassId, ClassView};
use lance_graph_contract::ontology::{DisplayTemplate, FieldRef};
use lance_graph_dt64::{BindStore, SchemaRev};
use od_ontology::behaviour_arms;
use od_ontology::behaviour_ledger::PINNED_SOURCE;
use od_ontology::compile_source;
use od_ontology::pinned_ore;
use ogar_action_handler::dt64::{
    register_defs_with_arms, ConsumerClasses, ConvertRefusal, TableOutcome,
};
use ogar_vocab::ActionDef;

const ACCOUNT_MOVE: ClassId = 0x0202;

/// Odoo's port as the consumer class mapping (`account_move` -> `0x0202`).
struct OdooPortClasses;

impl ConsumerClasses for OdooPortClasses {
    fn class_of(&self, concept: &str) -> Option<u16> {
        od_ontology::concept_classid(concept)
    }
}

/// `account_move`'s field basis: the `has_field` objects of the pinned ore,
/// in ore order.
struct AccountMoveFields(Vec<FieldRef>);

impl AccountMoveFields {
    fn from_ore() -> Self {
        let fields = pinned_ore::committed()
            .unwrap()
            .into_iter()
            .filter(|t| t.s == "odoo:account_move" && t.p == "has_field")
            .filter_map(|t| t.o.strip_prefix("odoo:account_move.").map(str::to_string))
            .map(|f| FieldRef::new(f.clone(), f))
            .collect();
        AccountMoveFields(fields)
    }
}

impl ClassView for AccountMoveFields {
    fn fields(&self, class: ClassId) -> &[FieldRef] {
        if class == ACCOUNT_MOVE {
            &self.0
        } else {
            &[]
        }
    }
    fn template(&self, _class: ClassId) -> DisplayTemplate {
        DisplayTemplate::Detail
    }
    fn dolce_category_id(&self, _class: ClassId) -> u8 {
        0
    }
    fn fields_at(&self, class: ClassId, _schema_rev: u32) -> Option<&[FieldRef]> {
        (class == ACCOUNT_MOVE).then_some(self.0.as_slice())
    }
}

/// The `ActionDef`s of `account_move` from the committed pinned source.
fn defs() -> Vec<ActionDef> {
    let class = compile_source(PINNED_SOURCE)
        .into_iter()
        .find(|c| {
            c.actions
                .first()
                .is_some_and(|a| a.object_class == "account_move")
        })
        .expect("account_move compiles");
    class.actions
}

/// A refusal's bucket: the converter's variant, and for an unknown field
/// whether the name is one of the class's own methods.
fn bucket(r: &ConvertRefusal, methods: &[String]) -> String {
    match r {
        ConvertRefusal::UnknownField { role, name } => {
            let kind = if methods.iter().any(|m| m == name) {
                "a method of the class"
            } else if name.contains('.') {
                "a relation path"
            } else {
                "another name"
            };
            format!("UnknownField {role:?}: {kind}")
        }
        ConvertRefusal::UnportedGuard { kausal } => {
            format!("UnportedGuard {}", kausal.split(':').next().unwrap_or(""))
        }
        other => format!("{other:?}"),
    }
}

#[test]
fn account_move_census_through_the_dt64_converter() {
    let defs = defs();
    let view = AccountMoveFields::from_ore();
    assert_eq!(view.0.len(), 143);
    let mut store = BindStore::new();
    let outcome = register_defs_with_arms(
        &mut store,
        &view,
        &OdooPortClasses,
        &behaviour_arms::arms(),
        "odoo account_move",
        &defs,
        SchemaRev(1),
    )
    .expect("the table is accepted");

    let methods: Vec<String> = defs.iter().map(|d| d.predicate.clone()).collect();
    let mut buckets: BTreeMap<String, usize> = BTreeMap::new();
    let mut registered = Vec::new();
    for row in &outcome.rows {
        match &row.result {
            Ok(r) => registered.push(r),
            Err(e) => *buckets.entry(bucket(e, &methods)).or_default() += 1,
        }
    }
    eprintln!("defs {} registered {}", defs.len(), registered.len());
    for (b, n) in &buckets {
        eprintln!("  refused {n:>4}  {b}");
    }
    for r in registered.iter().take(10) {
        eprintln!("  registered {:#010x} {}", r.behaviour, r.capability);
    }
    let mut other: BTreeMap<String, usize> = BTreeMap::new();
    for row in &outcome.rows {
        match &row.result {
            Err(ConvertRefusal::UnknownField { name, .. })
                if !methods.contains(name) && !name.contains('.') =>
            {
                *other.entry(name.clone()).or_default() += 1;
            }
            _ => {}
        }
        if ["action_post", "_post", "create", "_check_balanced"].contains(&row.predicate.as_str()) {
            eprintln!(
                "  {} -> {:?}",
                row.predicate,
                row.result
                    .as_ref()
                    .map(|r| format!("{:#010x}", r.behaviour))
            );
        }
    }
    let mut other: Vec<_> = other.into_iter().collect();
    other.sort_by_key(|o| std::cmp::Reverse(o.1));
    eprintln!("  other names: {:?}", &other[..other.len().min(15)]);
    assert_eq!(outcome.rows.len(), defs.len());
    assert!(registered
        .iter()
        .all(|r| r.on == ACCOUNT_MOVE && r.arm >= 0xF800));
    // Pinned at Odoo 9cd6f090, ruff ad0f825b, OGAR main of 2026-12-13. A change
    // in any of them changes these numbers and must be read, not re-pinned blind.
    // ruff ad0f825b (stale recordset bindings fixed) moved two methods from
    // registered to `Reads: a relation path`: `_get_reconciled_amls` and
    // `open_payments` read through a relation alias they had lost before.
    assert_eq!((defs.len(), registered.len()), (360, 83));
    let expected: BTreeMap<String, usize> = [
        ("UnknownField DependsPath: a relation path", 17),
        ("UnknownField DependsPath: another name", 1),
        ("UnknownField Reads: a method of the class", 77),
        ("UnknownField Reads: a relation path", 2),
        ("UnknownField Reads: another name", 160),
        ("UnportedGuard Constrains", 4),
        ("UnportedGuard Onchange", 16),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    assert_eq!(buckets, expected);
    // Every posting-path method is refused on a read that is not a field.
    for name in ["action_post", "_post", "create", "_check_balanced"] {
        let row = outcome.rows.iter().find(|r| r.predicate == name).unwrap();
        assert!(
            matches!(row.result, Err(ConvertRefusal::UnknownField { .. })),
            "{name}: {:?}",
            row.result
        );
    }
}

/// The crosswalk census (see [`account_move_census_with_crosswalk_reads`]):
/// the defs with their reads reduced to field reads, the outcome, and how
/// many reads were set aside.
fn crosswalk_census() -> (Vec<ActionDef>, TableOutcome, usize) {
    let mut defs = defs();
    let closure = od_ontology::closure::committed().unwrap();
    let cw = od_ontology::ore_crosswalk::crosswalk_with_closure(
        &pinned_ore::committed().unwrap(),
        "account_move",
        &closure,
    )
    .unwrap();
    let mut set_aside = 0;
    for d in &mut defs {
        let (kept, aside) = cw.field_reads(&d.reads);
        set_aside += aside.len();
        d.reads = kept;
    }
    let mut view = AccountMoveFields::from_ore();
    for f in od_ontology::ore_crosswalk::AUTOMATIC_FIELDS
        .iter()
        .copied()
        .chain(closure.fields())
    {
        if !view.0.iter().any(|r| r.predicate_iri == f) {
            view.0.push(FieldRef::new(f.to_string(), f.to_string()));
        }
    }
    let mut store = BindStore::new();
    let outcome = register_defs_with_arms(
        &mut store,
        &view,
        &OdooPortClasses,
        &behaviour_arms::arms(),
        "odoo account_move",
        &defs,
        SchemaRev(1),
    )
    .expect("the table is accepted");
    (defs, outcome, set_aside)
}

/// The same census after the crosswalk's read classification with the
/// model's closure: each def's reads are reduced to the ones that name a
/// field (`field_reads`), and the field basis adds the automatic fields every
/// model has and the fields the model has from other files. Method, class
/// attribute and ORM reads are set aside, never dropped; an unresolved read is
/// kept, so the def is still refused on it.
#[test]
fn account_move_census_with_crosswalk_reads() {
    let (defs, outcome, set_aside) = crosswalk_census();
    let cw = od_ontology::ore_crosswalk::crosswalk_with_closure(
        &pinned_ore::committed().unwrap(),
        "account_move",
        &od_ontology::closure::committed().unwrap(),
    )
    .unwrap();
    let methods: Vec<String> = defs.iter().map(|d| d.predicate.clone()).collect();
    let mut buckets: BTreeMap<String, usize> = BTreeMap::new();
    let mut registered = Vec::new();
    for row in &outcome.rows {
        match &row.result {
            Ok(r) => registered.push(r),
            Err(e) => *buckets.entry(bucket(e, &methods)).or_default() += 1,
        }
    }
    eprintln!("set aside {set_aside}; registered {}", registered.len());
    for (b, n) in &buckets {
        eprintln!("  refused {n:>4}  {b}");
    }
    // Pinned at Odoo 9cd6f090, ruff 4653ce68, OGAR main of 2026-12-13, against
    // the plain census's (360, 83): the "a method of the class" bucket (77)
    // is gone, and with the closure every read is placed, so no def is
    // refused on "another name" (160 without classification, 18 with it but
    // without the closure). Two defs that were refused on an unplaced name
    // now reach a relation path through an inherited field. Two more method
    // reads are set aside since ruff keeps the own recordset across a set
    // operation (`(draft_moves - other)._post()`, `to_post.write`).
    // `_get_invoice_report_filename` registers since `name.replace` is read as
    // the Char field `name`, not as a relation path (300 -> 301).
    assert_eq!(set_aside, 575);
    assert_eq!((defs.len(), registered.len()), (360, 301));
    let expected: BTreeMap<String, usize> = [
        ("UnknownField DependsPath: a relation path", 17),
        ("UnknownField Reads: a relation path", 22),
        ("UnportedGuard Constrains", 4),
        ("UnportedGuard Onchange", 16),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    assert_eq!(buckets, expected);
    // Every "another name" refusal would be a read the crosswalk could not
    // place, and slag there: nothing set aside comes back as a refusal, and
    // nothing unresolved is let through.
    let unresolved: Vec<String> = cw
        .slag
        .iter()
        .filter(|s| s.reason == od_ontology::ore_crosswalk::SlagReason::ReadTargetNotInClosure)
        .map(|s| {
            s.subject
                .trim_start_matches("account_move reads ")
                .to_string()
        })
        .collect();
    for row in &outcome.rows {
        if let Err(ConvertRefusal::UnknownField { role, name }) = &row.result {
            if format!("{role:?}") == "Reads" && !name.contains('.') {
                assert!(unresolved.contains(name), "{}: {name}", row.predicate);
            }
        }
    }
    // The posting entry and the balance check convert; `_post` is refused on
    // a relation path (`line_ids.matched_debit_ids`): `message_post`, which
    // stopped it before, is now `mail.thread`'s inherited method.
    for name in ["action_post", "create", "_check_balanced"] {
        let row = outcome.rows.iter().find(|r| r.predicate == name).unwrap();
        assert!(row.result.is_ok(), "{name}: {:?}", row.result);
    }
    let post = outcome
        .rows
        .iter()
        .find(|r| r.predicate == "_post")
        .unwrap();
    assert!(
        matches!(&post.result, Err(ConvertRefusal::UnknownField { name, .. }) if name == "line_ids.matched_debit_ids"),
        "{:?}",
        post.result
    );
}

/// The class proposer's emitter groups read through the behaviour furnace.
/// A proposal is a group of `account_move` fields that one witness ties
/// together. For an emitter group the witness is the method producing them:
/// when that method registers, the group has a DO address,
/// `account_move :: F###`, from the committed ledger (metal); when it does
/// not, the group carries the method's refusal (slag). A group tied by what
/// its fields read has no emitter and no address.
///
/// FAILS IF an arm moves, a proposal changes, or a method's registration
/// outcome changes.
#[test]
fn class_proposals_map_onto_behaviour_arms() {
    let (_, outcome, _) = crosswalk_census();
    let proposals: serde_json::Value = serde_json::from_str(include_str!(
        "../../../data/account_move.9cd6f090.proposals.json"
    ))
    .unwrap();
    let methods: Vec<String> = outcome.rows.iter().map(|r| r.predicate.clone()).collect();
    let mut got: Vec<(String, String)> = Vec::new();
    for p in proposals["proposals"].as_array().unwrap() {
        let w = &p["witness"];
        let line = if w["feature"] == "emitter" {
            let method = w["value"].as_str().unwrap().split_once(':').unwrap().1;
            let arm = behaviour_arms::arm_of(&format!("account_move::action_def::{method}"))
                .expect("every lifted method has an arm");
            let row = outcome
                .rows
                .iter()
                .find(|r| r.predicate == method)
                .expect("the emitter is a lifted method");
            match &row.result {
                Ok(reg) => {
                    assert_eq!(reg.arm, arm, "{method}");
                    format!("{method} metal {:#010X}", reg.behaviour)
                }
                Err(e) => format!("{method} slag {}", bucket(e, &methods)),
            }
        } else {
            "no emitter".to_string()
        };
        got.push((p["id"].as_str().unwrap().to_string(), line));
    }
    let path_dep = "slag UnknownField DependsPath: a relation path";
    let path_read = "slag UnknownField Reads: a relation path";
    let mut expected: Vec<(String, String)> = vec![
        (
            "P1",
            "_compute_abnormal_warnings metal 0x0202F867".to_string(),
        ),
        (
            "P2",
            "_compute_abnormal_warnings metal 0x0202F867".to_string(),
        ),
        ("P3", format!("_compute_amount {path_dep}")),
        ("P4", format!("_compute_amount {path_dep}")),
        ("P5", format!("_post {path_read}")),
        ("P6", "button_cancel metal 0x0202F91A".to_string()),
        (
            "P7",
            "_onchange_invoice_vendor_bill slag UnportedGuard Onchange".to_string(),
        ),
        ("P8", format!("action_switch_move_type {path_read}")),
        (
            "P9",
            "_compute_is_draft_duplicated_ref_ids metal 0x0202F85F".to_string(),
        ),
        (
            "P10",
            "_compute_is_draft_duplicated_ref_ids metal 0x0202F85F".to_string(),
        ),
        ("P11", "_compute_needed_terms metal 0x0202F839".to_string()),
        ("P12", "_compute_needed_terms metal 0x0202F839".to_string()),
        ("P13", "button_draft metal 0x0202F912".to_string()),
        (
            "P14",
            "_compute_show_payment_term_details metal 0x0202F84A".to_string(),
        ),
        (
            "P15",
            "_compute_show_payment_term_details metal 0x0202F84A".to_string(),
        ),
    ]
    .into_iter()
    .map(|(id, l)| (id.to_string(), l))
    .collect();
    expected.extend((16..=25).map(|n| (format!("P{n}"), "no emitter".to_string())));
    assert_eq!(got, expected);
}
