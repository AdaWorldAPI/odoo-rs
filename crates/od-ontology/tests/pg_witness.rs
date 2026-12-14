//! **PostgreSQL schema witness** — the legacy side of value parity.
//!
//! `data/account.9cd6f090.pg_columns.tsv` is the column catalogue Odoo itself
//! creates when it installs `account` into an empty PostgreSQL database
//! (`scripts/odoo_schema_witness.sh`; provenance in the `.provenance.json`
//! beside it). Nothing in odoo-rs writes it, so it is an independent witness
//! of what Odoo persists: the value oracle of the transcode playbook.
//!
//! This test does not compare anything with the lift yet. It keeps the
//! artifact honest: the file is exactly the shape the generator writes, its row
//! and table counts agree with its provenance, and it is pinned to the same
//! Odoo commit as the rest of `data/`.

use std::collections::BTreeSet;

const COLUMNS: &str = include_str!("../../../data/account.9cd6f090.pg_columns.tsv");
const PROVENANCE: &str = include_str!("../../../data/account.9cd6f090.pg_columns.provenance.json");
const ORE_PROVENANCE: &str =
    include_str!("../../../data/account_move.9cd6f090.ore.provenance.json");

const HEADER: &str = "table\tcolumn\tdata_type\tis_nullable\tchar_max_length";

/// The witness rows after the header, each split into its five fields.
fn rows() -> Vec<[&'static str; 5]> {
    let mut lines = COLUMNS.lines();
    assert_eq!(lines.next(), Some(HEADER), "header");
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            f.try_into()
                .unwrap_or_else(|f: Vec<&str>| panic!("{} fields, want 5: {line:?}", f.len()))
        })
        .collect()
}

#[test]
fn witness_rows_are_well_formed_and_unique() {
    let rows = rows();
    let mut seen = BTreeSet::new();
    for [table, column, data_type, nullable, max_len] in &rows {
        assert!(
            !table.is_empty() && !column.is_empty() && !data_type.is_empty(),
            "{table}.{column}"
        );
        assert!(
            matches!(*nullable, "YES" | "NO"),
            "{table}.{column} is_nullable={nullable}"
        );
        assert!(
            max_len.is_empty() || max_len.parse::<u32>().is_ok(),
            "{table}.{column} length={max_len}"
        );
        assert!(
            seen.insert((*table, *column)),
            "duplicate column {table}.{column}"
        );
    }
}

#[test]
fn witness_counts_match_its_provenance() {
    let p: serde_json::Value = serde_json::from_str(PROVENANCE).expect("provenance is JSON");
    let rows = rows();
    let tables: BTreeSet<&str> = rows.iter().map(|r| r[0]).collect();

    assert_eq!(p["columns"].as_u64(), Some(rows.len() as u64), "columns");
    // information_schema.columns also lists views; the provenance counts base
    // tables only, so the distinct table names can only be at least as many.
    let base_tables = p["tables"].as_u64().expect("tables") as usize;
    assert!(
        tables.len() >= base_tables,
        "{} names < {base_tables} base tables",
        tables.len()
    );

    assert_eq!(p["installed_module"], "account");
    assert_eq!(p["demo_data"], false);
    let installed: Vec<&str> = p["installed_modules"]
        .as_array()
        .expect("installed_modules")
        .iter()
        .filter_map(|m| m.as_str())
        .collect();
    assert!(
        installed.contains(&"account") && installed.contains(&"base"),
        "{installed:?}"
    );

    // Drift fuses from the 2026-12-14 run: a change means the generator, the
    // Odoo pin or PostgreSQL moved. Re-run the script, re-pin, say so.
    assert_eq!(rows.len(), 3_697, "columns (2026-12-14 fuse)");
    assert_eq!(base_tables, 370, "base tables (2026-12-14 fuse)");
    assert_eq!(installed.len(), 48, "installed modules (2026-12-14 fuse)");
    assert_eq!(
        rows.iter().filter(|r| r[0] == "account_move").count(),
        68,
        "account_move columns (2026-12-14 fuse)"
    );
}

#[test]
fn witness_is_pinned_to_the_same_odoo_commit_as_the_ore() {
    let p: serde_json::Value = serde_json::from_str(PROVENANCE).expect("provenance is JSON");
    let ore: serde_json::Value =
        serde_json::from_str(ORE_PROVENANCE).expect("ore provenance is JSON");
    assert_eq!(
        p["source_commit"], ore["source_commit"],
        "witness and ore read different Odoo commits"
    );
    assert_eq!(p["source"], "odoo");
}
