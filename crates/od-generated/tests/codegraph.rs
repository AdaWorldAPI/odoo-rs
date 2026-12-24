//! The call graph of the generated slice, read by lance-graph's own reader.
//!
//! The compiler decides what to compile by following calls. This asks
//! `lance-graph-codegraph` the same question over the committed store and
//! requires the same answer, so a call the store lost, or a function nobody
//! reaches, fails here.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use lance_graph_codegraph::Codegraph;
use serde_json::Value as Json;

fn harvest() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../harvest/lower")
}

fn report() -> Json {
    serde_json::from_str(&std::fs::read_to_string(harvest().join("odoo.report.json")).unwrap())
        .unwrap()
}

/// Every symbol the roots reach over confirmed and possible calls.
fn reached(graph: &mut Codegraph, roots: &[String]) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut open: Vec<String> = roots.to_vec();
    while let Some(symbol) = open.pop() {
        if !seen.insert(symbol.clone()) {
            continue;
        }
        let at = graph
            .pos(&symbol)
            .unwrap_or_else(|| panic!("{symbol} is not in the store"));
        let calls = graph.callees(at).unwrap();
        for mask in [&calls.graded.confirmed, &calls.graded.possible] {
            for (word, bits) in mask.iter().enumerate() {
                let bits = (0..64).filter(|b| bits >> b & 1 == 1);
                open.extend(
                    bits.filter_map(|b| graph.symbol((word * 64 + b) as u32).map(str::to_owned)),
                );
            }
        }
    }
    seen
}

#[test]
fn the_store_reaches_exactly_what_was_compiled() {
    let report = report();
    let units: BTreeSet<String> = report["units"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    let roots: Vec<String> = report["roots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let (owner, name) = r.as_str().unwrap().rsplit_once('.').unwrap();
            format!("odoo::{owner}::{name}")
        })
        .collect();
    let mut graph = Codegraph::open(&harvest()).unwrap();
    let all = reached(&mut graph, &roots);
    assert_eq!(all, units);
    // Not every function is a root, and no single root reaches them all.
    let one = reached(&mut graph, &roots[..1]);
    assert!(
        roots.len() < all.len() && one.len() * 2 < all.len(),
        "{} {} {}",
        roots.len(),
        one.len(),
        all.len()
    );
}

#[test]
fn nothing_was_left_out() {
    let report = report();
    assert_eq!(report["not_lowered"], 0);
    assert_eq!(report["slag"], serde_json::json!([]));
    let compiled = od_generated::METHODS.len() + od_generated::FUNCTIONS.len();
    let constants = 3; // `_INVERTDICT`, `BYPASS_LOCK_CHECK` and `TYPE_REVERSE_MAP`
    assert_eq!(report["lowered"], compiled + constants);
}
