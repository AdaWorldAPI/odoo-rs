//! The compiled methods at their addresses.

use std::collections::{BTreeMap, BTreeSet};

use od_invoice::behaviour;
use od_ontology::behaviour_arms;

/// The ledger has an arm for each method that has a place. `OD_ARMS_WRITE=1`
/// appends those that it lacks.
#[test]
fn every_placed_method_has_an_arm() {
    let wanted: BTreeSet<String> = behaviour::placed()
        .map(|(_, identity, _)| identity)
        .collect();
    let wanted: Vec<String> = wanted.into_iter().collect();
    let entries = behaviour_arms::entries();
    let extended = behaviour_arms::extend(&entries, &wanted);
    if std::env::var_os("OD_ARMS_WRITE").is_some() {
        let ledger = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../od-ontology/data/account_move.arms.tsv"
        );
        std::fs::write(ledger, behaviour_arms::render(&extended)).expect("it is written");
        return;
    }
    assert_eq!(extended, entries, "run with OD_ARMS_WRITE=1 to append");
}

/// An address leads to the method that the name leads to, on each class.
#[test]
fn an_address_is_the_method_that_the_name_is() {
    let mut seen = BTreeMap::new();
    let mut models = BTreeSet::new();
    let mut of_all = 0;
    for (on, identity, method) in behaviour::placed() {
        let address = behaviour::address(method.model, method.name).expect("it has a place");
        assert_eq!(address >> 16, u32::from(on));
        models.insert(method.model);
        assert!(address & 0xFFFF >= 0xF800, "{identity}");
        let found = behaviour::method(address).expect("a method stands there");
        assert_eq!(found.name, method.name);
        assert!(std::ptr::fn_addr_eq(found.f, method.f), "{identity}");
        of_all += usize::from(identity.starts_with("base::"));
        // Two models of one class share only what neither overrides.
        if let Some(before) = seen.insert(address, identity.clone()) {
            assert_eq!(before, identity);
            assert!(identity.starts_with("base::"));
        }
    }
    assert_eq!(
        (
            behaviour::placed().count(),
            models.len(),
            of_all,
            seen.len()
        ),
        (12_572, 91, 9143, 12_479)
    );
}

/// The addresses that the actions use are those of these methods.
#[test]
fn the_actions_stand_where_the_ledger_has_them() {
    use behaviour::at;
    for (address, model, name) in [
        (at::MOVE_CREATE, "account.move", "create"),
        (at::MOVE_WRITE, "account.move", "write"),
        (at::MOVE_UNLINK, "account.move", "unlink"),
        (at::MOVE_POST, "account.move", "action_post"),
        (at::MOVE_DRAFT, "account.move", "button_draft"),
        (at::MOVE_CANCEL, "account.move", "button_cancel"),
        (
            at::MOVE_ELECTRONIC,
            "account.move",
            "_get_invoice_legal_documents",
        ),
        (
            at::MOVE_BUSINESS_DOC,
            "account.move",
            "action_open_business_doc",
        ),
        (
            at::MOVE_ASSIGN,
            "account.move",
            "js_assign_outstanding_line",
        ),
        (
            at::MOVE_REMOVE,
            "account.move",
            "js_remove_outstanding_partial",
        ),
        (at::MOVE_SEARCH, "account.move", "search"),
        (at::MOVE_NEEDS_XML, "account.move", "_need_ubl_cii_xml"),
        (at::PARTNER_FORMAT, "res.partner", "_get_ubl_cii_edi_format"),
        (at::LINE_RECONCILE, "account.move.line", "reconcile"),
        (
            at::LINE_UNRECONCILE,
            "account.move.line",
            "remove_move_reconcile",
        ),
        (at::PAYMENT_CANCEL, "account.payment", "action_cancel"),
        (at::PAYMENT_DRAFT, "account.payment", "action_draft"),
        (at::PAYMENT_POST, "account.payment", "action_post"),
        (at::PAYMENT_REJECT, "account.payment", "action_reject"),
        (at::PAYMENT_VALIDATE, "account.payment", "action_validate"),
        (at::PAYMENT_CREATE, "account.payment", "create"),
        (at::PAYMENT_UNLINK, "account.payment", "unlink"),
        (at::PAYMENT_WRITE, "account.payment", "write"),
    ] {
        assert_eq!(
            behaviour::address(model, name),
            Some(address),
            "{model} {name}"
        );
    }
}

#[test]
fn what_has_no_class_or_no_arm_has_no_address() {
    // It is part of other models and has no records, so no class.
    let mut compiled = od_generated::METHODS.iter();
    assert!(compiled.any(|m| (m.model, m.name) == ("sequence.mixin", "_set_next_sequence")));
    assert_eq!(
        behaviour::address("sequence.mixin", "_set_next_sequence"),
        None
    );
    assert_eq!(behaviour::address("account.move", "no_such_method"), None);
    // The arm of a move, on the class of a payment.
    let of_a_move = behaviour::address("account.move", "button_draft").expect("it has one");
    let on_a_payment = 0x0205_0000 | (of_a_move & 0xFFFF);
    assert!(behaviour::method(on_a_payment).is_none());
    // What a model overrides does not stand on its class as `BaseModel` has it.
    let of_all = behaviour::address("res.currency", "_field_to_sql").expect("it has one");
    assert!(behaviour::method(of_all).is_some());
    let accounts = behaviour::address("account.account", "_field_to_sql").expect("it has one");
    let not_its_own = (accounts & 0xFFFF_0000) | (of_all & 0xFFFF);
    assert_ne!(accounts, not_its_own);
    assert!(behaviour::method(not_its_own).is_none());
}
