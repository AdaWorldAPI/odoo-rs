//! Odoo's own classes that are no models, `Domain`, `SQL`, `Query`, `Command`
//! and others: what is compiled of them against what they give in Odoo, as
//! `scripts/oracle/record_classes.py` recorded it.

use std::rc::Rc;

use ruff_python_polyfill::{format, Args, Ctx, MemoryHost};

const EXPECTED: &str = include_str!("class_cases.expected.tsv");

#[test]
fn they_give_what_they_do_in_odoo() {
    let host = Rc::new(MemoryHost::default());
    let ctx = Ctx::new(host, od_generated::METHODS, 12).with_classes(od_generated::CLASSES);
    let cases = od_generated::FUNCTIONS.iter();
    let given: Vec<String> = cases
        .filter_map(|(name, case)| {
            let name = name.strip_prefix("class_cases.")?;
            let given = case(&ctx, Args::new()).map(|v| format::repr(&v));
            name.starts_with("case_")
                .then(|| format!("{name}\t{}", given.unwrap_or_else(|e| format!("{e:?}"))))
        })
        .collect();
    let expected: Vec<&str> = EXPECTED.lines().collect();
    assert_eq!(given.len(), expected.len());
    for (given, expected) in given.iter().zip(expected) {
        assert_eq!(given, expected);
    }
}
