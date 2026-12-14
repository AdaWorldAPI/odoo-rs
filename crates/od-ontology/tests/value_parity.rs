//! Value parity of `account.move`: the committed reconciliation is current, grades
//! every column once, rejects malformed conventions, and reacts to the
//! conventions it is given (it can fire, and it can stay silent).

use std::collections::BTreeSet;

use od_ontology::value_parity::{parity, render, Conventions, Grade, ValueParity, ValueSlagReason};

const COMMITTED: &str = include_str!("../../../data/account_move.9cd6f090.value_parity.json");
const WITNESS: &str = include_str!("../../../data/account.9cd6f090.pg_columns.tsv");
const CONF: &str = include_str!("../../../data/value/odoo_storage.conf");
const LIFT: &str = include_str!("../../../data/account_move_real.py");

fn lifted() -> ogar_vocab::Class {
    od_ontology::compile_source(LIFT)
        .into_iter()
        .find(|c| c.class.name == "account_move")
        .expect("the lift has account_move")
        .class
}

fn witness_columns() -> BTreeSet<&'static str> {
    WITNESS
        .lines()
        .skip(1)
        .filter_map(|l| {
            let mut f = l.split('\t');
            (f.next() == Some("account_move")).then(|| f.next().expect("column"))
        })
        .collect()
}

fn run(conf: &str) -> ValueParity {
    let closure = od_ontology::closure::committed().expect("closure parses");
    parity(WITNESS, conf, &lifted(), &closure).expect("parity")
}

#[test]
fn the_committed_value_parity_is_current() {
    assert_eq!(
        render().expect("render"),
        COMMITTED,
        "stale: run od-ore-harvest"
    );
}

#[test]
fn every_witness_column_is_graded_once() {
    let p = run(CONF);
    let witness = witness_columns();
    assert_eq!(p.coverage.witness_columns, witness.len());
    for col in &witness {
        let n = p.rows.iter().filter(|r| r.column == *col).count();
        assert_eq!(n, 1, "{col} appears in {n} rows");
    }
    let distinct: BTreeSet<&str> = p.rows.iter().map(|r| r.column.as_str()).collect();
    assert_eq!(distinct.len(), p.rows.len(), "a column has two rows");
    let c = &p.coverage;
    assert_eq!(
        c.hit
            + c.type_drift
            + c.nullability_drift
            + c.declared_outside_model_file
            + c.declared_in_model_file
            + c.column_not_in_closure,
        c.witness_columns,
        "{c:?}"
    );
    assert_eq!(
        p.rows.len(),
        c.witness_columns + c.predicted_not_witnessed + c.no_column_expected,
        "{c:?}"
    );
    assert_eq!(c.slag, p.slag.len());
}

#[test]
fn conventions_reject_a_malformed_row() {
    assert!(Conventions::parse("orm_column=id\n").is_err());
    assert!(Conventions::parse("bogus=1\n").is_err());
    assert!(Conventions::parse("bogus=a:b\n").is_err());
    assert!(Conventions::parse("orm_column=:INTEGER\n").is_err());
    // Two rules for one (type, option) would predict by the first and diagnose
    // by the second.
    assert!(Conventions::parse(
        "kwarg_type=float:digits:NUMERIC\nkwarg_type=float:digits:DOUBLE PRECISION\n"
    )
    .is_err());
    assert_eq!(
        Conventions::parse("# only a comment\n\n   \n").expect("empty"),
        Conventions::default()
    );
}

#[test]
fn a_dropped_convention_row_changes_the_grade() {
    let line = "association=BelongsTo:INTEGER";
    assert_eq!(
        CONF.lines().filter(|l| l.trim() == line).count(),
        1,
        "the row is in the conf exactly once"
    );
    let without: String = CONF
        .lines()
        .filter(|l| l.trim() != line)
        .map(|l| format!("{l}\n"))
        .collect();

    let full = run(CONF);
    let full_row = full
        .rows
        .iter()
        .find(|r| r.column == "journal_id")
        .expect("journal_id row");
    assert!(
        full_row.predicted.is_some(),
        "journal_id predicted with the row"
    );
    assert!(
        full.slag
            .iter()
            .all(|s| s.reason != ValueSlagReason::AssociationKindNotInConventions),
        "the full conf has no unknown association kind"
    );

    let dropped = run(&without);
    let row = dropped
        .rows
        .iter()
        .find(|r| r.column == "journal_id")
        .expect("journal_id row");
    assert!(row.predicted.is_none(), "journal_id no longer predicted");
    assert_ne!(row.grade, Grade::Hit);
    // journal_id is declared in account_move.py, the lifted file itself, so
    // the gap is the lift's, not a base model's.
    assert_eq!(row.grade, Grade::DeclaredInModelFile);
    assert!(dropped
        .slag
        .iter()
        .any(|s| s.column == "journal_id" && s.reason == ValueSlagReason::DeclaredInModelFile));
    assert!(dropped
        .slag
        .iter()
        .any(|s| s.reason == ValueSlagReason::AssociationKindNotInConventions));
}

#[test]
fn a_non_stored_compute_is_not_predicted() {
    let class = lifted();
    let witness = witness_columns();
    let p = run(CONF);
    let attribute = |n: &str| class.attributes.iter().any(|a| a.name == n);

    let non_stored = class
        .computed_fields
        .iter()
        .find(|c| !c.stored && attribute(&c.field) && !witness.contains(c.field.as_str()))
        .expect("a non-stored computed attribute the witness lacks");
    let row = p
        .rows
        .iter()
        .find(|r| r.column == non_stored.field)
        .expect("its row");
    assert_eq!(row.grade, Grade::NoColumnExpected);
    assert!(row.predicted.is_none());
    assert!(
        p.slag.iter().all(|s| s.column != non_stored.field),
        "a non-stored compute makes no slag"
    );

    let stored = class
        .computed_fields
        .iter()
        .find(|c| c.stored && attribute(&c.field))
        .expect("a stored computed attribute");
    let row = p
        .rows
        .iter()
        .find(|r| r.column == stored.field)
        .expect("its row");
    assert!(row.predicted.is_some(), "{} is predicted", stored.field);
}

#[test]
fn a_kwarg_type_row_names_the_option_the_lift_dropped() {
    // invoice_currency_rate is `fields.Float(..., digits=0)`: Odoo stores it as
    // NUMERIC, the lift cannot carry `digits=0`, and the kwarg_type row is what
    // says the missing option is the cause rather than OGAR's type table.
    let line = "kwarg_type=float:digits:NUMERIC";
    assert_eq!(CONF.lines().filter(|l| l.trim() == line).count(), 1);
    let without: String = CONF
        .lines()
        .filter(|l| l.trim() != line)
        .map(|l| format!("{l}\n"))
        .collect();
    let remedy_of = |p: &ValueParity| {
        p.slag
            .iter()
            .find(|s| s.column == "invoice_currency_rate" && s.reason == ValueSlagReason::TypeDrift)
            .map(|s| s.remedy)
            .expect("invoice_currency_rate drifts")
    };
    use od_ontology::value_parity::ValueRemedy;
    assert_eq!(remedy_of(&run(CONF)), ValueRemedy::RuffOreExtension);
    assert_eq!(remedy_of(&run(&without)), ValueRemedy::OgarTypeRow);
    // sending_data (fields.Json) was the type-table remedy until OGAR's
    // pg_types.conf gained `ogar json JSONB`; it is a Hit now.
    let melted = run(CONF);
    let sending = melted
        .rows
        .iter()
        .find(|r| r.column == "sending_data")
        .expect("sending_data row");
    assert_eq!(sending.grade, Grade::Hit);
    assert!(melted.slag.iter().all(|s| s.column != "sending_data"));
    // Only options the IR carries may be named.
    assert!(Conventions::parse("kwarg_type=char:size_limit:TEXT\n").is_err());
    assert!(Conventions::parse("kwarg_type=float:digits\n").is_err());
}

#[test]
fn a_non_stored_computed_association_is_not_predicted() {
    // bank_partner_id / tax_country_id are computed Many2ones without store=:
    // no column, so no prediction and no slag, the same as a computed attribute.
    let class = lifted();
    let p = run(CONF);
    let computed_assocs: Vec<&str> = class
        .computed_fields
        .iter()
        .filter(|c| !c.stored && class.associations.iter().any(|a| a.name == c.field))
        .map(|c| c.field.as_str())
        .collect();
    assert!(
        computed_assocs.contains(&"bank_partner_id") && computed_assocs.contains(&"tax_country_id"),
        "{computed_assocs:?}"
    );
    for name in computed_assocs {
        let row = p
            .rows
            .iter()
            .find(|r| r.column == name)
            .unwrap_or_else(|| panic!("{name} has a row"));
        assert!(row.predicted.is_none(), "{name}");
        if row.witness.is_none() {
            assert_eq!(row.grade, Grade::NoColumnExpected, "{name}");
            assert!(
                p.slag.iter().all(|s| s.column != name),
                "{name} makes no slag"
            );
        }
    }
}

#[test]
fn a_witness_without_the_table_is_refused() {
    let closure = od_ontology::closure::committed().expect("closure parses");
    let header = WITNESS.lines().next().expect("header");
    let other_table = format!("{header}\nres_partner\tid\tinteger\tNO\t\n");
    let err = parity(&other_table, CONF, &lifted(), &closure)
        .err()
        .expect("no account_move column is an error");
    assert!(err.contains("account_move"), "{err}");
}

#[test]
fn a_closure_for_another_model_or_revision_is_refused() {
    let committed = od_ontology::closure::CLOSURE_JSON;
    assert!(od_ontology::value_parity::render_with(committed).is_ok());
    let other_rev = committed.replacen(
        "9cd6f090a8a21d9531c70ceec7f5c51271e24168",
        "0000000000000000000000000000000000000000",
        1,
    );
    assert_ne!(other_rev, committed, "the revision was replaced");
    assert!(od_ontology::value_parity::render_with(&other_rev).is_err());
    let other_model = committed.replacen(
        "\"model\": \"account_move\"",
        "\"model\": \"res_partner\"",
        1,
    );
    assert_ne!(other_model, committed, "the model was replaced");
    assert!(od_ontology::value_parity::render_with(&other_model).is_err());
}
