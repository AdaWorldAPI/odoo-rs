//! Per-method behavioural census of `account.move` (G5a).
//!
//! The field census keeps declarations apart from observations as aggregate
//! sets. This census keeps them per method, in separate relations, from the
//! pinned ore (`data/account_move.<rev>.ore.ndjson`):
//!
//! - **declared**: `has_function` on the model;
//! - **reads**: `reads_field` objects that are not declared methods;
//! - **calls (resolved)**: `reads_field` objects that ARE declared methods of
//!   the model. The producer records the callee of `self.m(...)` as a load
//!   (EXO-621), which is what makes these resolvable;
//! - **calls (unresolved)**: `calls` objects, the ORM-mutator dispatch strings
//!   (`self.flush_recordset`), not resolved to a declared method here;
//! - **writes** / **writes if blank**: `writes_field` / `writes_if_blank`;
//! - **traverses**: `traverses_relation`;
//! - **computes**: fields whose `emitted_by` names the method;
//! - **declared depends**: the `depends_on` of the fields it computes, split
//!   into local members and dotted relation paths;
//! - **raises**: `raises`;
//! - **name convention**: [`MethodKind::classify`] on the name. A convention,
//!   not evidence; kept beside the evidence and compared, never merged.
//!
//! Nothing here merges a declared dependency with an observed read: where they
//! differ, both sides are kept as [`MethodFacts::depends_not_read`] and
//! [`MethodFacts::read_not_depended`].

use std::collections::{BTreeMap, BTreeSet};

use crate::field_census::{member, triples, MODEL};
use crate::recompute_dag::MethodKind;

/// Everything the pinned ore says about one method.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodFacts {
    /// Member name, without the model prefix.
    pub name: String,
    /// Kind by name convention (`_compute_*`, `_check_*`, …).
    pub convention: MethodKind,
    /// Members read that are not declared methods.
    pub reads: BTreeSet<String>,
    /// Declared methods of the model this one calls on its own recordset.
    pub calls: BTreeSet<String>,
    /// Dispatch strings not resolved to a declared method.
    pub calls_unresolved: BTreeSet<String>,
    /// Members written unconditionally.
    pub writes: BTreeSet<String>,
    /// Members written only when blank.
    pub writes_if_blank: BTreeSet<String>,
    /// Relations traversed.
    pub traverses: BTreeSet<String>,
    /// Fields that name this method as their compute (`emitted_by`).
    pub computes: BTreeSet<String>,
    /// Local members the computed fields declare as dependencies.
    pub depends: BTreeSet<String>,
    /// Dotted relation paths the computed fields declare as dependencies.
    pub depends_paths: BTreeSet<String>,
    /// Exceptions raised.
    pub raises: BTreeSet<String>,
}

impl MethodFacts {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            convention: MethodKind::classify(name),
            reads: BTreeSet::new(),
            calls: BTreeSet::new(),
            calls_unresolved: BTreeSet::new(),
            writes: BTreeSet::new(),
            writes_if_blank: BTreeSet::new(),
            traverses: BTreeSet::new(),
            computes: BTreeSet::new(),
            depends: BTreeSet::new(),
            depends_paths: BTreeSet::new(),
            raises: BTreeSet::new(),
        }
    }

    /// Declared local dependencies the body never reads.
    #[must_use]
    pub fn depends_not_read(&self) -> BTreeSet<&String> {
        self.depends.difference(&self.reads).collect()
    }

    /// Members the body reads that no computed field declares as a dependency.
    /// Only meaningful for a method that computes something.
    #[must_use]
    pub fn read_not_depended(&self) -> BTreeSet<&String> {
        self.reads.difference(&self.depends).collect()
    }

    /// Fields that name this method as compute but that its body never writes.
    #[must_use]
    pub fn computed_not_written(&self) -> BTreeSet<&String> {
        self.computes
            .iter()
            .filter(|f| !self.writes.contains(*f) && !self.writes_if_blank.contains(*f))
            .collect()
    }

    /// Whether evidence (a field names it as compute) agrees with the name.
    #[must_use]
    pub fn convention_agrees(&self) -> bool {
        (self.convention == MethodKind::Compute) != self.computes.is_empty()
    }
}

/// Builds the census from the committed pinned ore, one record per declared
/// method.
#[must_use]
pub fn census() -> BTreeMap<String, MethodFacts> {
    let ore = triples(crate::pinned_ore::ORE_NDJSON);
    let mut out: BTreeMap<String, MethodFacts> = ore
        .iter()
        .filter(|(s, p, _)| p == "has_function" && s == MODEL)
        .filter_map(|(_, _, o)| member(o))
        .map(|n| (n.to_owned(), MethodFacts::new(n)))
        .collect();
    let methods: BTreeSet<String> = out.keys().cloned().collect();

    // Field -> its declared dependencies, split local / dotted.
    let mut field_deps: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (s, p, o) in &ore {
        if p == "depends_on" {
            if let (Some(f), Some(d)) = (member(s), member(o)) {
                field_deps.entry(f).or_default().push(d);
            }
        }
    }

    for (s, p, o) in &ore {
        if p == "emitted_by" {
            if let (Some(field), Some(m)) = (member(s), member(o)) {
                if let Some(f) = out.get_mut(m) {
                    f.computes.insert(field.to_owned());
                    for d in field_deps.get(field).into_iter().flatten() {
                        if d.contains('.') {
                            f.depends_paths.insert((*d).to_owned());
                        } else {
                            f.depends.insert((*d).to_owned());
                        }
                    }
                }
            }
            continue;
        }
        let Some(f) = member(s).and_then(|m| out.get_mut(m)) else {
            continue;
        };
        let obj = || member(o).map(str::to_owned);
        match p.as_str() {
            "reads_field" => {
                if let Some(x) = obj() {
                    if methods.contains(&x) {
                        f.calls.insert(x);
                    } else {
                        f.reads.insert(x);
                    }
                }
            }
            "calls" => {
                f.calls_unresolved.insert(o.clone());
            }
            "writes_field" => f.writes.extend(obj()),
            "writes_if_blank" => f.writes_if_blank.extend(obj()),
            "traverses_relation" => f.traverses.extend(obj()),
            "raises" => {
                f.raises.insert(o.clone());
            }
            _ => {}
        }
    }
    out
}

/// Members `name` reads directly or through the methods it calls (resolved
/// calls only, transitively). Kept apart from [`MethodFacts::reads`]: a
/// declared dependency read only by a helper is satisfied here and not there.
#[must_use]
pub fn reads_through_calls(census: &BTreeMap<String, MethodFacts>, name: &str) -> BTreeSet<String> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut stack = vec![name];
    let mut out = BTreeSet::new();
    while let Some(m) = stack.pop() {
        if !seen.insert(m) {
            continue;
        }
        if let Some(f) = census.get(m) {
            out.extend(f.reads.iter().cloned());
            stack.extend(f.calls.iter().map(String::as_str));
        }
    }
    out
}
