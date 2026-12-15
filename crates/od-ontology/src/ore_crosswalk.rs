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
//! - **reads** ([`MethodReads`]): every `reads_field` triple of a method of
//!   the model, classified by what its object names ([`ReadKind`]). ruff
//!   records any attribute load on a bound recordset as `reads_field`, so the
//!   objects mix field reads with the model's own methods (`action_post`
//!   loads `self._post` to call it), Odoo `BaseModel` names (`env`,
//!   `mapped`), automatic fields (`id`) and names this file does not declare
//!   (`message_post`, from an inherited mixin). Each read gets exactly one
//!   kind; an unresolved name stays [`ReadKind::Unresolved`] and is slag,
//!   never dropped as "not a field".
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

use crate::closure::{Closure, DeclKind, Role};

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

/// Odoo `BaseModel` names that are not fields of a model: the environment and
/// registry handles, record identity helpers, and the recordset API. A read of
/// one of these is [`ReadKind::OrmApi`] unless the model declares a field or
/// method of the same name (`account_move` overrides `create`, `write`,
/// `unlink` and `copy`; those reads are [`ReadKind::OwnMethod`]).
pub const ORM_API: &[&str] = &[
    "_context",
    "_cr",
    "_fields",
    "_ids",
    "_name",
    "_origin",
    "_table",
    "_uid",
    "browse",
    "check_access",
    "copy",
    "create",
    "default_get",
    "ensure_one",
    "env",
    "exists",
    "fetch",
    "fields_get",
    "filtered",
    "filtered_domain",
    "flush_model",
    "flush_recordset",
    "grouped",
    "has_access",
    "ids",
    "invalidate_model",
    "invalidate_recordset",
    "mapped",
    "new",
    "pool",
    "read",
    "read_group",
    "search",
    "search_count",
    "search_fetch",
    "search_read",
    "sorted",
    "sudo",
    "try_lock_for_update",
    "unlink",
    "update",
    "with_company",
    "with_context",
    "with_env",
    "with_prefetch",
    "with_user",
    "write",
];

/// Fields `BaseModel` adds to every model: `id` and `display_name` always, and
/// the four access-log fields unless the model sets `_log_access = False`.
/// `account_move.py` at [`crate::pinned_ore::ODOO_REV`] does not set it.
pub const AUTOMATIC_FIELDS: &[&str] = &[
    "create_date",
    "create_uid",
    "display_name",
    "id",
    "write_date",
    "write_uid",
];

/// What the object of a `reads_field` triple names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub enum ReadKind {
    /// A field the ore declares on the model (`has_field`).
    Field,
    /// One of [`AUTOMATIC_FIELDS`].
    AutomaticField,
    /// A path whose first segment is a declared or automatic field
    /// (`line_ids.balance`). Later segments are on another model and are not
    /// checked. A path through a field the ore types as a scalar is not one:
    /// it is that field's read (`name.replace` reads `name`).
    RelationPath,
    /// A method of the model (`has_function`): the load of a method to call or
    /// pass it. `action_post` loading `self._post` is one.
    OwnMethod,
    /// An [`ORM_API`] name, or a path through one (`env.user`).
    OrmApi,
    /// None of the above. Without a closure the name may be declared by an
    /// inherited model whose source is not harvested; with one, by an addon
    /// outside the dependency closure or dynamically. The ore cannot say.
    Unresolved,
    /// With a closure: a field declared by another file that extends the
    /// model (`payment_ids`, in `account_payment.py`).
    ExtensionField,
    /// With a closure: a field of a base, delegated base or `base` extension
    /// (`access_token`, from `portal.mixin`).
    InheritedField,
    /// With a closure: a method of an extension, a base or a `base`
    /// extension (`message_post`, from `mail.thread`).
    InheritedMethod,
    /// With a closure: a class attribute of the model or of one of those
    /// files (`_sequence_index`, from `sequence.mixin`).
    ClassAttribute,
}

/// One read, classified. `target` is the object without the model prefix,
/// with trailing [`ORM_API`] segments removed from a relation path
/// (`line_ids.mapped` → `line_ids`, a [`ReadKind::Field`]).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct ClassifiedRead {
    pub kind: ReadKind,
    pub target: String,
    /// The object as the ore spells it, without the model prefix.
    pub read: String,
    /// With a closure: the file of the declaration that decided the kind.
    pub declared_in: Option<String>,
}

/// The classified reads of one method of the model, sorted and distinct.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MethodReads {
    pub method: String,
    pub reads: Vec<ClassifiedRead>,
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
    /// Calls to the model's own methods: ruff records them in
    /// `Function::self_calls`, which `ruff_spo_triplet::expand` does not emit,
    /// so the ore holds them only as `reads_field` of the method name.
    SelfCallNotExpanded,
    /// A read whose object is not a field, method or `BaseModel` name of the
    /// model in this file (crosswalk without a closure).
    ReadTargetNotInFile,
    /// A read whose object the closure does not declare either (crosswalk
    /// with a closure).
    ReadTargetNotInClosure,
}

/// The ruff capability that would supply a slag fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Remedy {
    /// A new or extended predicate in `ruff_python_spo` / `ruff_spo_triplet`.
    RuffOreExtension,
    /// Harvest the source of the models this one inherits from.
    HarvestBaseModels,
    /// Observe an installed registry: the name may come from an addon outside
    /// the dependency closure or be built at run time.
    ObserveRegistry,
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
    /// `reads_field` triples whose subject is a method of the model.
    pub reads_field: usize,
    /// Those triples by [`ReadKind`]; the values sum to `reads_field`.
    pub reads_by_kind: BTreeMap<ReadKind, usize>,
    /// With a closure: its harvested files.
    pub closure_files: usize,
    /// With a closure: distinct fields the model has from other files. They
    /// resolve reads but are not rows: the facts are the model file's fields,
    /// as zammad-rs counts module attributes in `skipped_in_modules`.
    pub closure_fields_not_rows: usize,
}

/// The crosswalk of one model.
#[derive(Debug, Clone, Serialize)]
pub struct OreCrosswalk {
    pub model: String,
    pub facts: Vec<FieldFact>,
    pub inherit_edges: Vec<InheritEdge>,
    pub slag: Vec<Slag>,
    pub coverage: CrosswalkCoverage,
    /// The classified reads of every method that has any, by method name.
    /// Not serialized: [`CrosswalkCoverage::reads_by_kind`] and the
    /// [`SlagReason::ReadTargetNotInFile`] slag carry the summary.
    #[serde(skip)]
    pub method_reads: Vec<MethodReads>,
    #[serde(skip)]
    fields: BTreeSet<String>,
    #[serde(skip)]
    methods: BTreeSet<String>,
    /// Fields of the model the ore types as scalars (`field_type`, no
    /// `relation_kind`): a path through one of them cannot reach another
    /// model, so its tail is a value method (`name.replace`).
    #[serde(skip)]
    scalar_fields: BTreeSet<String>,
    #[serde(skip)]
    closure: Option<Closure>,
}

impl OreCrosswalk {
    /// Classifies one read of the model, spelled as `reads_field` objects are
    /// without the model prefix (`currency_id`, `line_ids.balance`, `env`).
    ///
    /// A single name is a [`ReadKind::Field`], [`ReadKind::OwnMethod`],
    /// [`ReadKind::AutomaticField`] or [`ReadKind::OrmApi`], in that order of
    /// precedence, else [`ReadKind::Unresolved`]. A path takes the kind of its
    /// first segment; trailing [`ORM_API`] segments are removed from a path
    /// through a field, so `line_ids.mapped` is the field read `line_ids`.
    #[must_use]
    pub fn classify_read(&self, read: &str) -> ClassifiedRead {
        let mut segments: Vec<&str> = read.split('.').collect();
        let head = segments[0];
        let is_field = self.fields.contains(head);
        // The closure's first declaration of the head, unless the model's own
        // file already declares it as a field or method.
        let declared = if is_field || self.methods.contains(head) {
            None
        } else {
            self.closure
                .as_ref()
                .and_then(|c| c.declarations(head).into_iter().next())
        };
        let declared_in = declared.as_ref().map(|d| d.path.clone());
        let classified = |kind, target: &str| ClassifiedRead {
            kind,
            target: target.to_string(),
            read: read.to_string(),
            declared_in: declared_in.clone(),
        };
        let closure_field = declared.as_ref().and_then(|d| match (d.kind, d.role) {
            (DeclKind::Field, Role::ModelExtension) => Some(ReadKind::ExtensionField),
            (DeclKind::Field, _) => Some(ReadKind::InheritedField),
            _ => None,
        });
        let is_automatic = !is_field && closure_field.is_none() && AUTOMATIC_FIELDS.contains(&head);
        let is_framework = |name: &str| match &self.closure {
            Some(c) => c.is_framework_member(name) || ORM_API.contains(&name),
            None => ORM_API.contains(&name),
        };
        if segments.len() == 1 {
            return if is_field {
                classified(ReadKind::Field, head)
            } else if self.methods.contains(head) {
                classified(ReadKind::OwnMethod, head)
            } else if let Some(kind) = closure_field {
                classified(kind, head)
            } else if let Some(d) = &declared {
                let kind = if d.kind == DeclKind::Method {
                    ReadKind::InheritedMethod
                } else {
                    ReadKind::ClassAttribute
                };
                classified(kind, head)
            } else if is_automatic {
                classified(ReadKind::AutomaticField, head)
            } else if is_framework(head) {
                classified(ReadKind::OrmApi, head)
            } else {
                classified(ReadKind::Unresolved, head)
            };
        }
        if is_field || is_automatic || closure_field.is_some() {
            while segments.len() > 1 && segments.last().is_some_and(|s| ORM_API.contains(s)) {
                segments.pop();
            }
            // A scalar field reaches no other model: whatever follows it is a
            // method on its value (`name.replace`), so the read is the field.
            if is_field && self.scalar_fields.contains(head) {
                segments.truncate(1);
            }
            if segments.len() == 1 {
                let kind = if is_field {
                    ReadKind::Field
                } else if let Some(kind) = closure_field {
                    kind
                } else {
                    ReadKind::AutomaticField
                };
                return classified(kind, head);
            }
            return classified(ReadKind::RelationPath, &segments.join("."));
        }
        if is_framework(head) && !self.methods.contains(head) && declared.is_none() {
            return classified(ReadKind::OrmApi, read);
        }
        classified(ReadKind::Unresolved, read)
    }

    /// The reads a DT64 conversion of a method should check against the
    /// model's fields, and the reads it should not.
    ///
    /// Kept, by target: field, extension-field, inherited-field,
    /// automatic-field and relation-path reads, and every
    /// [`ReadKind::Unresolved`] read unchanged, so a conversion still refuses
    /// a name nothing places. Set aside: own and inherited methods, class
    /// attributes and [`ReadKind::OrmApi`] reads, which name no field.
    /// Nothing is dropped: every input read is in exactly one of the two
    /// lists.
    #[must_use]
    pub fn field_reads(&self, reads: &[String]) -> (Vec<String>, Vec<ClassifiedRead>) {
        let mut kept = Vec::new();
        let mut set_aside = Vec::new();
        for read in reads {
            let c = self.classify_read(read);
            match c.kind {
                ReadKind::OwnMethod
                | ReadKind::OrmApi
                | ReadKind::InheritedMethod
                | ReadKind::ClassAttribute => set_aside.push(c),
                ReadKind::Unresolved => kept.push(c.read),
                ReadKind::Field
                | ReadKind::AutomaticField
                | ReadKind::RelationPath
                | ReadKind::ExtensionField
                | ReadKind::InheritedField => {
                    if !kept.contains(&c.target) {
                        kept.push(c.target);
                    }
                }
            }
        }
        (kept, set_aside)
    }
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
pub fn crosswalk(
    triples: &[Triple],
    model: &str,
    inherit_witness: &BTreeMap<String, InheritKind>,
) -> Result<OreCrosswalk, String> {
    crosswalk_impl(triples, model, inherit_witness, None)
}

/// [`crosswalk`] with the model's [`Closure`]: the inheritance witness comes
/// from the closure's reading of the model's class body, and reads are
/// classified against the closure's declarations as well. A read the closure
/// does not declare stays [`ReadKind::Unresolved`] and is
/// [`SlagReason::ReadTargetNotInClosure`] slag.
///
/// # Errors
///
/// When the ore declares no field of `model`, or the closure is of another
/// model.
pub fn crosswalk_with_closure(
    triples: &[Triple],
    model: &str,
    closure: &Closure,
) -> Result<OreCrosswalk, String> {
    if closure.model != model {
        return Err(format!(
            "ore-crosswalk: the closure is of {}, not {model}",
            closure.model
        ));
    }
    crosswalk_impl(triples, model, &closure.inherit_witness(), Some(closure))
}

#[allow(clippy::too_many_lines)]
fn crosswalk_impl(
    triples: &[Triple],
    model: &str,
    inherit_witness: &BTreeMap<String, InheritKind>,
    closure: Option<&Closure>,
) -> Result<OreCrosswalk, String> {
    let model_iri = format!("odoo:{model}");
    let mut fields: BTreeMap<String, (BTreeSet<Emitter>, BTreeSet<String>)> = BTreeMap::new();
    let mut coverage = CrosswalkCoverage {
        triples: triples.len(),
        ..CrosswalkCoverage::default()
    };
    let mut methods = BTreeSet::new();
    let mut typed: BTreeSet<String> = BTreeSet::new();
    let mut relational: BTreeSet<String> = BTreeSet::new();
    for t in triples {
        match t.p.as_str() {
            "field_type" => {
                if let Some(f) = member(&t.s, model) {
                    typed.insert(f.to_string());
                }
            }
            "relation_kind" => {
                if let Some(f) = member(&t.s, model) {
                    relational.insert(f.to_string());
                }
            }
            _ => {}
        }
        if t.s == model_iri && t.p == "has_field" {
            if let Some(f) = member(&t.o, model) {
                fields.entry(f.to_string()).or_default();
            }
        }
        if t.s == model_iri && t.p == "has_function" {
            if let Some(m) = member(&t.o, model) {
                methods.insert(m.to_string());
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

    let mut cw = OreCrosswalk {
        model: model.to_string(),
        facts: Vec::new(),
        inherit_edges: Vec::new(),
        slag: Vec::new(),
        coverage: CrosswalkCoverage::default(),
        method_reads: Vec::new(),
        fields: fields.keys().cloned().collect(),
        methods,
        scalar_fields: typed.difference(&relational).cloned().collect(),
        closure: closure.cloned(),
    };
    let prefix = format!("{model_iri}.");
    let mut reads: BTreeMap<String, BTreeSet<ClassifiedRead>> = BTreeMap::new();
    let mut unresolved: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for t in triples.iter().filter(|t| t.p == "reads_field") {
        let Some(method) = member(&t.s, model).filter(|m| cw.methods.contains(*m)) else {
            continue;
        };
        let read = t.o.strip_prefix(&prefix).unwrap_or(&t.o);
        let c = cw.classify_read(read);
        coverage.reads_field += 1;
        *coverage.reads_by_kind.entry(c.kind).or_default() += 1;
        if c.kind == ReadKind::Unresolved {
            unresolved
                .entry(c.target.clone())
                .or_default()
                .insert(format!("{} reads_field {}", t.s, t.o));
        }
        reads.entry(method.to_string()).or_default().insert(c);
    }
    let own_method_reads = coverage
        .reads_by_kind
        .get(&ReadKind::OwnMethod)
        .copied()
        .unwrap_or(0);
    if own_method_reads > 0 {
        slag.insert(Slag {
            reason: SlagReason::SelfCallNotExpanded,
            remedy: Remedy::RuffOreExtension,
            subject: model.to_string(),
            detail: format!(
                "{own_method_reads} reads_field triples name a method of {model}: calls ruff records in Function::self_calls, which ruff_spo_triplet::expand does not emit"
            ),
            source_lines: None,
            near_miss: Vec::new(),
        });
    }
    let bases: Vec<&str> = edges
        .iter()
        .map(|e: &InheritEdge| e.base.as_str())
        .collect();
    for (target, readers) in unresolved {
        let (reason, remedy, detail) = match closure {
            None => (
                SlagReason::ReadTargetNotInFile,
                Remedy::HarvestBaseModels,
                format!(
                    "not a field, method or BaseModel name of {model} in this file; it may be declared by an inherited model ({}) whose source is not harvested",
                    bases.join(", ")
                ),
            ),
            Some(c) => (
                SlagReason::ReadTargetNotInClosure,
                Remedy::ObserveRegistry,
                format!(
                    "declared neither by {model} nor by any of the {} files of its closure over {} addons, nor by BaseModel; it may come from an addon outside the closure or be built at run time",
                    c.files.len(),
                    c.addons.len()
                ),
            ),
        };
        slag.insert(Slag {
            reason,
            remedy,
            subject: format!("{model} reads {target}"),
            detail,
            source_lines: None,
            near_miss: readers.into_iter().collect(),
        });
    }
    cw.method_reads = reads
        .into_iter()
        .map(|(method, reads)| MethodReads {
            method,
            reads: reads.into_iter().collect(),
        })
        .collect();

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
    if let Some(c) = closure {
        coverage.closure_files = c.files.len();
        coverage.closure_fields_not_rows = c
            .fields()
            .into_iter()
            .filter(|f| !cw.fields.contains(*f))
            .count();
    }
    coverage.slag = slag.len();
    cw.facts = facts;
    cw.inherit_edges = edges.into_iter().collect();
    cw.slag = slag.into_iter().collect();
    cw.coverage = coverage;
    Ok(cw)
}
