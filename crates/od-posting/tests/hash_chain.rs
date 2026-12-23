//! The hash chain against the hashes Odoo stored
//! (`tests/fixtures/hash_chain.observed.json`).

use od_posting::integrity::{Chain, Record};
use serde_json::Value;

fn chain() -> Vec<(Record, String)> {
    let observed: Value =
        serde_json::from_str(include_str!("fixtures/hash_chain.observed.json")).expect("fixture");
    observed["chain"]
        .as_array()
        .expect("chain")
        .iter()
        .map(|link| {
            let record = link["record"].as_object().expect("record");
            let record = record
                .iter()
                .map(|(k, v)| (k.clone(), v.as_str().expect("text").to_string()))
                .collect();
            (record, link["hash"].as_str().expect("hash").to_string())
        })
        .collect()
}

#[test]
fn odoo_stored_these_hashes() {
    let links = chain();
    assert_eq!(links.len(), 4);
    let mut from_start = Chain::after(None);
    let mut previous: Option<String> = None;
    for (record, hash) in &links {
        assert_eq!(&from_start.push(record), hash);
        // Continued from the stored hash, as a later transaction does.
        assert_eq!(&Chain::after(previous.as_deref()).push(record), hash);
        previous = Some(hash.clone());
    }
}

#[test]
fn a_changed_amount_changes_every_later_hash() {
    let links = chain();
    let mut tampered = Chain::after(None);
    for (i, (record, hash)) in links.iter().enumerate() {
        let mut record = record.clone();
        if i == 1 {
            let debit = record
                .iter_mut()
                .find(|(k, v)| k.ends_with("_debit") && *v != "0.00")
                .expect("a debit");
            debit.1.push('1');
        }
        assert_eq!(&tampered.push(&record) == hash, i == 0, "link {i}");
    }
}
