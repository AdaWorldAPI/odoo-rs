//! The account.move field census, pinned (G1): declarations kept apart from
//! observations, every dimension independent, codebook positions untouched.

use std::collections::BTreeSet;

use od_ontology::field_census::{census, Contradiction, Origin, Resolution, Standing};

fn set<const N: usize>(xs: [Origin; N]) -> BTreeSet<Origin> {
    xs.into_iter().collect()
}

#[test]
fn the_census_is_pinned() {
    let c = census();
    let count = |f: &dyn Fn(&od_ontology::field_census::FieldFacts) -> bool| {
        c.fields.values().filter(|x| f(x)).count()
    };
    assert_eq!(c.fields.len(), 420);
    // G1b: every candidate holds a position; admitted fields all do.
    assert_eq!(count(&|f| f.position.is_some()), 420);
    assert_eq!(count(&|f| f.admitted()), 268);
    assert_eq!(count(&|f| f.resolution() == Resolution::Unresolved), 152);
    assert_eq!(count(&|f| f.resolution() == Resolution::Ambiguous), 0);
    // Admitted names with and without a position; positioned names refused.
    assert_eq!(count(&|f| f.admitted() && f.position.is_some()), 268);
    assert_eq!(count(&|f| f.admitted() && f.position.is_none()), 0);
    assert_eq!(count(&|f| !f.admitted() && f.position.is_some()), 152);
    // Why positioned names are refused.
    let against = |k: Contradiction| count(&|f| f.against.contains(&k));
    assert_eq!(
        (
            against(Contradiction::Path),
            against(Contradiction::Method),
            against(Contradiction::OrmName)
        ),
        (76, 11, 9)
    );
    // Not admitted splits into evidence for another representation and names
    // that wait for evidence.
    let standing = |s: Standing| count(&|f| f.standing() == s);
    assert_eq!(
        (
            standing(Standing::Admitted),
            standing(Standing::OtherRepresentation),
            standing(Standing::AwaitingEvidence)
        ),
        (268, 96, 56)
    );
    let w = &c.witnesses;
    assert_eq!(
        (
            w.declared.len(),
            w.read.len(),
            w.written.len(),
            w.methods.len()
        ),
        (143, 321, 108, 360)
    );
}

#[test]
fn a_declared_name_with_a_contradiction_is_ambiguous_and_refused() {
    // The real data has no such name today (pinned: 0 ambiguous), so the rule
    // is exercised on constructed facts: a declaration plus evidence that the
    // name is a method must not admit it.
    let f = od_ontology::field_census::FieldFacts {
        name: "x".to_owned(),
        origin: set([Origin::DeclaredInAddon]),
        against: [Contradiction::Method].into_iter().collect(),
        computed: false,
        read: true,
        written: false,
        position: Some(("account_move.field".to_owned(), 3)),
    };
    assert_eq!(f.resolution(), Resolution::Ambiguous);
    assert!(!f.admitted());
    let clean = od_ontology::field_census::FieldFacts {
        against: BTreeSet::new(),
        ..f
    };
    assert_eq!(clean.resolution(), Resolution::Resolved);
    assert!(clean.admitted());
}

#[test]
fn declarations_and_observations_stay_apart() {
    let c = census();
    let w = &c.witnesses;
    // A declared field is never also a declared method.
    assert!(w.declared.is_disjoint(&w.methods));
    // Reading is observation: many read names are not declared fields here.
    let read_not_declared = w.read.difference(&w.declared).count();
    assert!(read_not_declared > 100, "{read_not_declared}");
    // A read alone admits nothing: every admitted name has an origin.
    for f in c.fields.values().filter(|f| f.read && f.origin.is_empty()) {
        assert!(!f.admitted(), "{} admitted on a read alone", f.name);
    }
}

#[test]
fn the_dimensions_are_independent() {
    let c = census();
    // An addon-and-here declared, computed field that methods also write.
    assert!(c
        .fields
        .values()
        .any(|f| f.origin.contains(&Origin::DeclaredHere)
            && f.origin.contains(&Origin::DeclaredInAddon)
            && f.computed
            && f.written));
    // A declared field that is neither computed nor written.
    assert!(c
        .fields
        .values()
        .any(|f| f.origin.contains(&Origin::DeclaredHere) && !f.computed && !f.written));
    // A framework field that is also declared by an addon keeps both origins.
    assert_eq!(
        c.fields["display_name"].origin,
        set([Origin::DeclaredInAddon, Origin::Framework])
    );
}

#[test]
fn id_is_framework_evidence_not_a_python_declaration() {
    let f = &census().fields["id"];
    assert_eq!(f.origin, set([Origin::Framework]));
    assert!(f.admitted());
    assert!(f.read, "methods read id");
}

#[test]
fn the_ten_form_fields_without_a_code_are_now_resolved_and_positioned() {
    let c = census();
    for name in [
        "statement_id",
        "tax_calculation_rounding_method",
        "is_sale_installed",
        "tax_cash_basis_origin_move_id",
        "user_id",
        "invoice_origin",
        "qr_code_method",
        "invoice_cash_rounding_id",
        "reversed_entry_id",
    ] {
        let f = &c.fields[name];
        assert!(f.origin.contains(&Origin::DeclaredHere), "{name}");
        assert!(f.admitted(), "{name}");
        assert_eq!(
            f.position.as_ref().map(|(g, _)| g.as_str()),
            Some("account_move.field#2"),
            "{name} is appended after the harvest"
        );
    }
    let id = &c.fields["id"];
    assert!(id.admitted());
    assert_eq!(id.position, Some(("account_move.field#2".to_owned(), 143)));
}

#[test]
fn misallocated_symbols_keep_their_address_but_are_refused() {
    let c = census();
    for (name, why) in [
        ("company_id.country_code", Contradiction::Path),
        ("browse", Contradiction::OrmName),
        ("_check_total_amount", Contradiction::Method),
    ] {
        let f = &c.fields[name];
        assert!(f.against.contains(&why), "{name}");
        assert!(f.position.is_some(), "{name} keeps its historical address");
        assert!(!f.admitted(), "{name} admitted as a field");
        assert_eq!(f.standing(), Standing::OtherRepresentation, "{name}");
    }
    // The two methods the codebook harvest saw read as fields are not fields.
    for m in ["_compute_name", "_compute_tax_country_id"] {
        assert!(c.fields.get(m).is_none_or(|f| !f.admitted()), "{m}");
        assert!(c.witnesses.methods.contains(m), "{m} is a declared method");
    }
}
