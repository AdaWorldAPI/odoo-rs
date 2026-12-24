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
    let is_class = |name: &str| od_generated::CLASSES.iter().any(|class| class.name == name);
    let roots: Vec<String> = report["roots"]
        .as_array()
        .unwrap()
        .iter()
        // A class is no function.
        .filter(|r| !is_class(r.as_str().unwrap()))
        .map(|r| {
            let (owner, name) = r.as_str().unwrap().rsplit_once('.').unwrap();
            format!("odoo::{owner}::{name}")
        })
        .collect();
    let mut graph = Codegraph::open(&harvest()).unwrap();
    // The store has calls. What is read (`@get`), and a class with what Python
    // calls by itself or registers at an import, is reached in another way, so
    // the search begins there too, and says whether every method is called.
    let owner = |unit: &str| unit.split("::").nth(1).unwrap().to_owned();
    let of_a_class = |unit: &&String| {
        let owner = owner(unit);
        unit.ends_with("@get") || is_class(&owner) || owner.starts_with("odoo.")
    };
    let starts: Vec<String> = roots
        .iter()
        .chain(units.iter().filter(of_a_class))
        .cloned()
        .collect();
    let mut all = reached(&mut graph, &starts);
    // A call of a class goes to the class itself, which is no function.
    all.retain(|unit| !is_class(unit.trim_start_matches("odoo::")));
    let differ: Vec<&String> = all.symmetric_difference(&units).collect();
    assert!(differ.is_empty(), "{differ:?}");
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

/// What was not compiled is in the report, and an error when it is called.
#[test]
fn what_was_left_out_is_an_error() {
    let report = report();
    let source = include_str!("../src/lib.rs");
    let count = |what: &str| report[what].as_u64().unwrap();
    let functions = source.matches("\npub fn ").count();
    let left = source.matches("rt::call::not_lowered(").count();
    assert_eq!(count("lowered") + count("not_lowered"), functions as u64);
    assert_eq!(count("not_lowered"), left as u64);
    assert!(left * 20 < functions, "{left} of {functions}");
}
