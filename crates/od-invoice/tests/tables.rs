//! The tables that say what is read and what is refused name what there is.

use od_orm::Registry;

const FIELDS: &str = include_str!("../../../harvest/registry/fields.tsv");
const MODELS: &str = include_str!("../../../harvest/registry/models.tsv");
const CHECKS: &str = include_str!("../../../harvest/registry/constraints.tsv");

fn rows(table: &str) -> Vec<Vec<&str>> {
    let lines = table.lines().filter(|l| !l.starts_with('#'));
    lines.map(|l| l.split('\t').collect()).collect()
}

#[test]
fn every_row_names_a_model_and_a_field() {
    let registry = Registry::parse(FIELDS, MODELS, CHECKS).unwrap();
    let rows = rows(include_str!("../src/rows.tsv"));
    assert_eq!(rows[0], ["model", "field", "sql"]);
    for row in &rows[1..] {
        let [model, field, sql] = row[..] else {
            panic!("{row:?}")
        };
        assert!(registry.fields(model).next().is_some(), "{model}");
        let read = |m: &str| rows.iter().any(|r| r[0] == m && r[1] == "*");
        assert!(read(model), "{model} is not read");
        if field == "search" {
            assert_eq!(sql, "", "{model}");
        } else if let Some(name) = field.strip_prefix("one2many ") {
            let field = registry
                .field(model, name)
                .unwrap_or_else(|| panic!("{model}.{name}"));
            assert_eq!(
                (field.kind.as_str(), sql),
                ("one2many", ""),
                "{model}.{name}"
            );
            assert!(
                read(&field.comodel),
                "{} of {model}.{name} is not read",
                field.comodel
            );
        } else {
            assert!(
                field == "*" || registry.field(model, field.trim_end_matches('?')).is_some(),
                "{model}.{field}"
            );
            assert!(!sql.is_empty(), "{row:?}");
        }
    }
}

#[test]
fn every_refusal_has_a_name_and_a_condition() {
    for row in rows(include_str!("../src/refused.tsv")) {
        assert!(
            row.len() == 2 && row.iter().all(|cell| !cell.is_empty()),
            "{row:?}"
        );
    }
}
