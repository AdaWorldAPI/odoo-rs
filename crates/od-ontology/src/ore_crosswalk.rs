//! The crosswalk from ruff ore to the facts the class proposer groups.
//!
//! The input is the ore of one Odoo model ([`crate::pinned_ore`]): triples,
//! nothing else. The output keeps three things apart:
//!
//! - **facts** ([`FieldFact`]): what the ore states about each declared field
//!   of the model. Every emitter of a field is kept: a field written by a
//!   compute method and by an onchange method has two emitters, and both reach
//!   the proposer.
//! - **inheritance edges** ([`InheritEdge`]): each `inherits_from` triple, with
//!   the declaration kind it was written in. The ore does not say whether a
//!   base came from `_inherit` (Python method inheritance) or `_inherits`
//!   (field delegation, no method inheritance), so the kind is
//!   [`InheritKind::Unknown`] unless a separate source-qualified witness says
//!   otherwise. The two kinds are never folded into one.
//! - **slag** ([`Slag`]): every fact the proposer would need that the ore does
//!   not hold, typed by reason, with the ruff capability that could supply it.
//!   A missing permission, guard, trigger or effect-order fact is slag, never a
//!   known negative: an empty permission list here means "not harvested", not
//!   "no permission".
//!
//! Nothing here reads Python or Odoo, registers anything, or decides what Odoo
//! does at run time. Method calls the posting slice depends on are checked
//! against the ore; a call the ore does not hold is slag with the source lines
//! a person read it from, labelled as a person's reading.

use std::collections::{BTreeMap, BTreeSet};

use ruff_spo_triplet::Triple;
use serde::Serialize;

/// How a method is recorded as producing a field's value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub enum EmitVia {
    /// `(field, emitted_by, method)`: the field names the method (a `compute=`
    /// method, or an onchange method ruff attributes to the field).
    EmittedBy,
    /// `(method, writes_field, field)`: the method body assigns the field.
    WritesField,
}

impl EmitVia {
    fn label(self) -> &'static str {
        match self {
            Self::EmittedBy => "emitted_by",
            Self::WritesField => "writes_field",
        }
    }
}

/// One method that produces a field's value, and how the ore says so.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Emitter {
    /// The method name, without the model (`_compute_currency_id`).
    pub method: String,
    pub via: EmitVia,
}

impl Emitter {
    /// The witness value a proposer groups by: `<via>:<method>`.
    #[must_use]
    pub fn witness(&self) -> String {
        format!("{}:{}", self.via.label(), self.method)
    }
}

/// Whether a fact is known. The crosswalk never turns `NotHarvested` into an
/// empty known value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Known<T> {
    Known(T),
    /// The ore has no predicate that could carry the fact.
    NotHarvested,
}

/// What the ore states about one field of the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldFact {
    /// The model, in table form (`account_move`).
    pub model: String,
    /// The field name (`currency_id`).
    pub field: String,
    /// Every distinct emitter the ore records, sorted. Empty means the ore
    /// records none, not that the field is never written.
    pub emitters: Vec<Emitter>,
    /// The field's `depends_on` paths, sorted and distinct.
    pub depends_on: Vec<String>,
    /// The field's `groups=` permission. The ore has no predicate for it.
    pub permission: Known<Vec<String>>,
    /// The field's write guard (`readonly=`, `states=`). The ore has no
    /// predicate for it.
    pub guard: Known<String>,
}

/// The source declaration an `inherits_from` triple came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum InheritKind {
    /// `_inherit = [...]`: the model inherits the base's fields and methods.
    Inherit,
    /// `_inherits = {...}`: the model delegates the base's fields through a
    /// many2one and does not inherit its methods.
    Inherits,
    /// The ore does not say which declaration it was.
    Unknown,
}

/// One `(model, inherits_from, base)` triple and its declaration kind.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct InheritEdge {
    pub model: String,
    pub base: String,
    pub kind: InheritKind,
}

impl InheritEdge {
    /// Whether the base's Python methods are inherited. `None` when the kind
    /// is not witnessed: an unknown kind is neither eligible nor ineligible.
    #[must_use]
    pub fn inherits_methods(&self) -> Option<bool> {
        match self.kind {
            InheritKind::Inherit => Some(true),
            InheritKind::Inherits => Some(false),
            InheritKind::Unknown => None,
        }
    }
}

/// Why a fact the slice needs is not in the facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum SlagReason {
    /// Field `groups=`: no ore predicate carries it.
    PermissionNotHarvested,
    /// Field `readonly=` / `states=`: no ore predicate carries it.
    GuardNotHarvested,
    /// The order of the writes inside a method body: triples are unordered.
    EffectOrderNotHarvested,
    /// `@api.onchange` / `@api.constrains` trigger fields: not expanded to triples.
    TriggerNotHarvested,
    /// An `inherits_from` triple whose declaration kind is not witnessed.
    InheritKindNotWitnessed,
    /// A method call the slice needs and the ore does not hold.
    CallNotEmitted,
    /// A field write the slice needs and the ore does not hold.
    WriteNotEmitted,
}

/// The ruff capability that would supply a slag fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Remedy {
    /// A new or extended predicate in `ruff_python_spo` / `ruff_spo_triplet`.
    RuffOreExtension,
}

/// One fact the ore does not hold.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Slag {
    pub reason: SlagReason,
    pub remedy: Remedy,
    /// What is missing, with the subject it is about.
    pub subject: String,
    pub detail: String,
    /// For a fact read from the source by a person: the lines at
    /// [`crate::pinned_ore::ODOO_REV`]. `None` for slag the ore shows itself.
    pub source_lines: Option<&'static str>,
    /// Triples of the ore with the demanded subject and object under another
    /// predicate: what ruff did emit in place of the demanded fact.
    pub near_miss: Vec<String>,
}

/// A call or write the `account.move` posting slice needs, read from the
/// pinned source by a person. Each is checked against the ore; one the ore does
/// not hold becomes slag.
pub struct Demand {
    pub reason: SlagReason,
    /// `(subject, predicate, object)` as the ore would spell it.
    pub triple: (&'static str, &'static str, &'static str),
    pub detail: &'static str,
    pub source_lines: &'static str,
}

/// The posting path: `action_post` → `_post` → `to_post.write({'state': 'posted', ...})`.
/// Lines are at [`crate::pinned_ore::ODOO_REV`]; they are the same reading as
/// erp-rs `crates/erp-harvest/src/lib.rs` `DEMANDS`.
pub const POSTING_DEMANDS: [Demand; 2] = [
    Demand {
        reason: SlagReason::CallNotEmitted,
        triple: ("odoo:account_move.action_post", "calls", "_post"),
        detail: "action_post calls self._post(soft=False)",
        source_lines: "6230-6251",
    },
    Demand {
        reason: SlagReason::WriteNotEmitted,
        triple: (
            "odoo:account_move._post",
            "writes_field",
            "odoo:account_move.state",
        ),
        detail: "_post sets state to posted through to_post.write({'state': 'posted', ...})",
        source_lines: "5601-5846",
    },
];

/// Counts that let a reader check the crosswalk added and dropped nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CrosswalkCoverage {
    pub triples: usize,
    pub fields: usize,
    /// `emitted_by` triples of the model's fields.
    pub emitted_by: usize,
    /// `writes_field` triples onto the model's fields.
    pub writes_field: usize,
    /// Distinct emitters kept across all fields. Equals
    /// `emitted_by + writes_field` less exact duplicates.
    pub emitters_kept: usize,
    /// Fields with two or more emitters.
    pub multi_emitter_fields: usize,
    pub inherit_edges: usize,
    pub slag: usize,
}

/// The crosswalk of one model.
#[derive(Debug, Clone, Serialize)]
pub struct OreCrosswalk {
    pub model: String,
    pub facts: Vec<FieldFact>,
    pub inherit_edges: Vec<InheritEdge>,
    pub slag: Vec<Slag>,
    pub coverage: CrosswalkCoverage,
}

fn member<'a>(iri: &'a str, model: &str) -> Option<&'a str> {
    iri.strip_prefix("odoo:")?
        .strip_prefix(model)?
        .strip_prefix('.')
        .filter(|m| !m.contains('.'))
}

/// Builds the crosswalk of `model` (table form, `account_move`) from its ore.
///
/// `inherit_witness` maps a base name to the declaration kind a separate,
/// source-qualified witness gives for it. Without an entry the edge's kind is
/// [`InheritKind::Unknown`].
///
/// # Errors
///
/// When the ore declares no field of `model`.
#[allow(clippy::too_many_lines)]
pub fn crosswalk(
    triples: &[Triple],
    model: &str,
    inherit_witness: &BTreeMap<String, InheritKind>,
) -> Result<OreCrosswalk, String> {
    let model_iri = format!("odoo:{model}");
    let mut fields: BTreeMap<String, (BTreeSet<Emitter>, BTreeSet<String>)> = BTreeMap::new();
    let mut coverage = CrosswalkCoverage {
        triples: triples.len(),
        ..CrosswalkCoverage::default()
    };
    for t in triples {
        if t.s == model_iri && t.p == "has_field" {
            if let Some(f) = member(&t.o, model) {
                fields.entry(f.to_string()).or_default();
            }
        }
    }
    if fields.is_empty() {
        return Err(format!(
            "ore-crosswalk: the ore declares no field of {model}"
        ));
    }
    let mut edges = BTreeSet::new();
    let mut slag = BTreeSet::new();
    for t in triples {
        match t.p.as_str() {
            "emitted_by" => {
                if let (Some(f), Some(m)) = (member(&t.s, model), member(&t.o, model)) {
                    if let Some(entry) = fields.get_mut(f) {
                        coverage.emitted_by += 1;
                        entry.0.insert(Emitter {
                            method: m.to_string(),
                            via: EmitVia::EmittedBy,
                        });
                    }
                }
            }
            "writes_field" => {
                if let (Some(m), Some(f)) = (member(&t.s, model), member(&t.o, model)) {
                    if let Some(entry) = fields.get_mut(f) {
                        coverage.writes_field += 1;
                        entry.0.insert(Emitter {
                            method: m.to_string(),
                            via: EmitVia::WritesField,
                        });
                    }
                }
            }
            "depends_on" => {
                if let Some(f) = member(&t.s, model) {
                    if let Some(entry) = fields.get_mut(f) {
                        let dep =
                            t.o.strip_prefix(&format!("{model_iri}."))
                                .unwrap_or(&t.o)
                                .to_string();
                        entry.1.insert(dep);
                    }
                }
            }
            "inherits_from" if t.s == model_iri => {
                let base = t.o.strip_prefix("odoo:").unwrap_or(&t.o).to_string();
                let kind = inherit_witness
                    .get(&base)
                    .copied()
                    .unwrap_or(InheritKind::Unknown);
                if kind == InheritKind::Unknown {
                    slag.insert(Slag {
                        reason: SlagReason::InheritKindNotWitnessed,
                        remedy: Remedy::RuffOreExtension,
                        subject: format!("{model} inherits_from {base}"),
                        detail: "inherits_from does not record whether the base came from _inherit or _inherits; ruff_python_spo reads _inherit only and does not harvest _inherits".into(),
                        source_lines: None,
                        near_miss: Vec::new(),
                    });
                }
                edges.insert(InheritEdge {
                    model: model.to_string(),
                    base,
                    kind,
                });
            }
            _ => {}
        }
    }

    // The posting demands are statements about account_move only.
    let demands: &[Demand] = if model == "account_move" {
        &POSTING_DEMANDS
    } else {
        &[]
    };
    for d in demands {
        let (s, p, o) = d.triple;
        let object = |t: &Triple| t.o == o || t.o.ends_with(&format!(".{o}"));
        let held = triples.iter().any(|t| t.s == s && t.p == p && object(t));
        if !held {
            slag.insert(Slag {
                reason: d.reason,
                remedy: Remedy::RuffOreExtension,
                subject: format!("{s} {p} {o}"),
                detail: d.detail.into(),
                source_lines: Some(d.source_lines),
                near_miss: triples
                    .iter()
                    .filter(|t| t.s == s && t.p != p && object(t))
                    .map(|t| format!("{} {} {}", t.s, t.p, t.o))
                    .collect(),
            });
        }
    }
    // Facts no ore predicate can carry, one line each for the whole model.
    for (reason, detail) in [
        (
            SlagReason::PermissionNotHarvested,
            "no triple carries a field's groups=; every field's permission is NotHarvested",
        ),
        (
            SlagReason::GuardNotHarvested,
            "no triple carries a field's readonly= or states=; every field's guard is NotHarvested",
        ),
        (
            SlagReason::TriggerNotHarvested,
            "@api.onchange and @api.constrains trigger fields are not expanded to triples",
        ),
        (
            SlagReason::EffectOrderNotHarvested,
            "triples are unordered; the order of writes inside a method body is not in the ore",
        ),
    ] {
        slag.insert(Slag {
            reason,
            remedy: Remedy::RuffOreExtension,
            subject: model.to_string(),
            detail: detail.into(),
            source_lines: None,
            near_miss: Vec::new(),
        });
    }

    let facts: Vec<FieldFact> = fields
        .into_iter()
        .map(|(field, (emitters, deps))| FieldFact {
            model: model.to_string(),
            field,
            emitters: emitters.into_iter().collect(),
            depends_on: deps.into_iter().collect(),
            permission: Known::NotHarvested,
            guard: Known::NotHarvested,
        })
        .collect();
    coverage.fields = facts.len();
    coverage.emitters_kept = facts.iter().map(|f| f.emitters.len()).sum();
    coverage.multi_emitter_fields = facts.iter().filter(|f| f.emitters.len() > 1).count();
    coverage.inherit_edges = edges.len();
    coverage.slag = slag.len();
    Ok(OreCrosswalk {
        model: model.to_string(),
        facts,
        inherit_edges: edges.into_iter().collect(),
        slag: slag.into_iter().collect(),
        coverage,
    })
}
