//! Odoo's `action_post` plugged into OGAR from odoo-rs: the table, its
//! executor and its arm ledger live in `od_ontology::odoo_capabilities`, and
//! OGAR activates them for this consumer only.

use lance_graph_contract::class_view::{ClassId, ClassView};
use lance_graph_contract::ontology::{DisplayTemplate, FieldRef};
use lance_graph_dt64::{BindStore, SchemaRev};
use od_ontology::odoo_capabilities::{self, ACTION_NAMES, CONSUMER};
use od_ontology::pinned_ore;
use ogar_action_handler::dt64::{
    register_consumer_table_activated, register_domain_table_activated_with_arms, CanonicalClasses,
    TableRefusal,
};
use ogar_vocab::capability_registry::{resolve_hotplug, resolve_hotplug_with, HotplugDrift};

const COMMERCIAL_DOCUMENT: ClassId = 0x0202;

/// `account_move`'s field basis from the pinned ore.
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
        if class == COMMERCIAL_DOCUMENT {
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
        (class == COMMERCIAL_DOCUMENT).then_some(self.0.as_slice())
    }
}

/// Every capability in the table is a method of `account_move` in the pinned
/// ore. FAILS IF a name is added that the harvest does not contain.
#[test]
fn every_capability_is_a_method_in_the_pinned_ore() {
    let ore = pinned_ore::committed().unwrap();
    for name in ACTION_NAMES {
        let object = format!("odoo:account_move.{name}");
        assert!(
            ore.iter()
                .any(|t| t.s == "odoo:account_move" && t.p == "has_function" && t.o == object),
            "{name} is not a method in the pinned ore"
        );
    }
}

/// The table's rows land on `commercial_document` through OGAR's codebook,
/// and every identity has exactly one arm in the consumer range.
#[test]
fn the_table_and_its_ledger_agree() {
    let entries = odoo_capabilities::entries();
    assert_eq!(
        entries,
        vec![("action_post".to_string(), COMMERCIAL_DOCUMENT)]
    );
    let ids: Vec<String> = odoo_capabilities::actions()
        .into_iter()
        .map(|d| d.identity)
        .collect();
    let ledger = od_ontology::behaviour_arms::entries();
    for id in &ids {
        let arms: Vec<u16> = ledger
            .iter()
            .filter(|(i, _)| i == id)
            .map(|&(_, a)| a)
            .collect();
        assert_eq!(arms.len(), 1, "{id}");
        assert!(arms[0] >= 0xF800, "{id} takes a consumer arm");
    }
}

/// Activation sees the table for this consumer only.
#[test]
fn the_table_activates_for_odoo_only() {
    let table = odoo_capabilities::table();
    let (_, caps) = resolve_hotplug_with(CONSUMER, &[COMMERCIAL_DOCUMENT], ACTION_NAMES, &[&table])
        .expect("od-ontology activates");
    assert_eq!(caps, ["action_post"]);
    for consumer in [CONSUMER, "erp-ledger", "lance-graph-sap"] {
        assert_eq!(
            resolve_hotplug(consumer, &[COMMERCIAL_DOCUMENT], &[]),
            Err(HotplugDrift::NoCapabilitiesFor(COMMERCIAL_DOCUMENT)),
            "{consumer} without the table"
        );
    }
}

/// `action_post` registers as a DT64 method at `commercial_document :: F800`
/// through the consumer path, and is refused by OGAR's central path.
#[test]
fn action_post_registers_through_the_consumer_path() {
    let view = AccountMoveFields::from_ore();
    let table = odoo_capabilities::table();
    let arms = odoo_capabilities::arms();
    let mut store = BindStore::new();

    assert_eq!(
        register_domain_table_activated_with_arms(
            &mut store,
            &view,
            &CanonicalClasses,
            &arms,
            &table,
            CONSUMER,
            ACTION_NAMES,
            SchemaRev(1),
        )
        .err(),
        Some(TableRefusal::NotActivated(HotplugDrift::NoCapabilitiesFor(
            COMMERCIAL_DOCUMENT
        )))
    );
    assert_eq!(store.class_count(), 0);

    let outcome = register_consumer_table_activated(
        &mut store,
        &view,
        &CanonicalClasses,
        &arms,
        &table,
        CONSUMER,
        ACTION_NAMES,
        SchemaRev(1),
    )
    .expect("od-ontology registers its table");
    let registered: Vec<_> = outcome.registered().collect();
    assert_eq!(registered.len(), 1);
    let post = registered[0];
    assert_eq!(post.capability, "action_post");
    assert_eq!(post.on, COMMERCIAL_DOCUMENT);
    assert_eq!(post.arm, 0xF800);
    assert_eq!(post.behaviour, 0x0202_F800);
    assert_eq!(store.class_count(), 1);
}
