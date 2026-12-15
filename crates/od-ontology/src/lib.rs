//! `od-ontology` — Odoo's business-logic ontology, lowered into the OGAR V3
//! transpile substrate.
//!
//! # What this is
//!
//! Odoo is not a SQL app with logic bolted on; **Odoo's ORM is an ontology**.
//! Every construct — `fields.Monetary(compute=…, store=True)`,
//! `@api.depends('line_ids.balance')`, `@api.constrains`, `def action_post`,
//! `_sql_constraints` — is a runtime assertion the framework executes. The
//! 22 245-triple SPO corpus already extracted from the Odoo source
//! (`lance_graph::graph::spo::odoo_ontology`) *is* that ontology in
//! machine-readable form.
//!
//! **`SurrealQL` is deprecated** (operator ruling 2026-07-06: *"`SurrealQL` is
//! absolutely deprecated. OGAR V3 for transpile substrate, lance-graph V3 for
//! database."*). This crate no longer lowers the ontology into a bespoke
//! `SurrealQL` DDL AST; it lowers Odoo model source straight through the OGAR
//! transpile substrate (`compile_source`) and pulls canonical classids
//! (`concept_classid` / `render_classid`) from the shared OGAR codebook.
//! Classes sink into the lance-graph V3 database (16-byte facet key,
//! canon-high classid), not a `SurrealQL` string.
//!
//! ```text
//!   Odoo .py source  ──compile_source──►  Vec<CompiledClass>  (OGAR IR: Class + ActionDef + facet)
//! ```
//!
//! # What this is NOT
//!
//! - **Not an ORM.** There is no sink-in marshalling layer.
//! - **Not a `SurrealQL` codegen tool.** The former `corpus_to_schema` /
//!   `ToSql` / `schema_to_classes` / `emit_via_ogar*` DDL-emit path has been
//!   deleted (the `SurrealQL` fork); see `docs/W3.3-DELETE-GATE-MATRIX.md`.
//!
//! # Faithful now vs deferred
//!
//! The *reactive wiring* (which field recomputes over what, which guard fires,
//! which method materialises which field, which relations link where) is 100%
//! derivable from the corpus. The compute/guard *bodies* (Python expressions)
//! port incrementally.
//!
//! # Pulling a canonical classid
//!
//! ```no_run
//! use od_ontology::{compile_source, concept_classid};
//!
//! let src = std::fs::read_to_string("account_move.py").unwrap();
//! let classes = compile_source(&src);
//! assert_eq!(concept_classid("account_move"), Some(0x0202));
//! ```

mod alignment;
mod inheritance;
mod mro;
mod ogar_actions;
// The OGAR substrate consumption surface (formerly `ogar_bridge` — renamed:
// the bridge pattern is deprecated per CONSUMER-BRIDGE-DEPRECATION; this is a
// direct, always-compiled-in consumer of `ogar-vocab` + the transpile substrate).
mod ogar;
mod recompute_dag;
mod relations;
mod triple;
mod view_mask;

/// Inert groups of fields that share a witness (ported from zammad-rs).
pub mod class_proposer;
/// Append-only codebook: every harvested name's fixed `(group, code)`.
pub mod codebook;
/// `account.move` field census: declarations kept apart from observations.
pub mod field_census;
pub mod behaviour_ledger;
pub mod method_census;
/// Compile-time codebook tables, generated from `data/codebook.tsv`.
pub mod codebook_gen;
/// The declarations a model's reads can resolve to outside its own file.
pub mod closure;
#[cfg(feature = "cli")]
pub mod effective_mro;
/// The `F###` behaviour vocabulary: the append-only arm ledger.
pub mod behaviour_arms;
/// One codebook page as the class view positions are read through.
#[cfg(feature = "fieldmask")]
pub mod codebook_page;
/// Odoo's own capability table, plugged into OGAR from this crate.
pub mod odoo_capabilities;
/// The committed `account.move` class proposals.
pub mod odoo_class_proposals;
/// Ruff ore -> field facts, inheritance edges with their declaration kind, and
/// typed slag.
pub mod ore_crosswalk;
/// The ruff ore of `account.move` at the pinned Odoo revision.
pub mod pinned_ore;
/// Value parity: Odoo's PostgreSQL witness against the lift and Odoo's storage
/// conventions.
pub mod value_parity;

pub use ogar::{compile_source, concept_classid, render_classid, ODOO_APP_PREFIX};

/// Behavioral-arm lowering — Odoo's reactive lifecycle → `ogar_vocab::ActionDef`.
/// See `specs/W3-BEHAVIORAL-ARM-SCOPE.md`.
#[allow(deprecated)] // corpus DO-arm stays exported as the kausal-parity witness
pub use ogar_actions::{corpus_action_rows, corpus_to_actions};

/// Re-export the canonical OGAR codebook constants (e.g.
/// `class_ids::BILLABLE_WORK_ENTRY`) so consumers can symbol-bind to the
/// shared ids rather than copy hex literals.
pub use ogar_vocab::class_ids;

pub use alignment::{
    dolce_odoo, resolve_odoo, strip_odoo_prefix, DolceMarker, OdooFamily, OdooSeedRow,
    OntologyBundleId, OwlPivot, FAMILY_BILLING_CORE, FAMILY_HR_FOUNDATION, FAMILY_PRODUCT_CATALOG,
    FAMILY_SMB_ACCOUNTING, FAMILY_SMB_FOUNDRY_CUSTOMER, FAMILY_SMB_FOUNDRY_INVOICE, ODOO_BUNDLE_ID,
    ODOO_EDGE_WHITELIST, ODOO_INHERITS_FROM_FIBOFND_V1, ODOO_NAMESPACE_IRI, ODOO_SEED,
    ODOO_TTL_SOURCES,
};
pub use inheritance::InheritanceMap;
pub use mro::{Mro, MroError};
pub use view_mask::{
    extract_view_fields, field_universe, mint_codebook_mask, mint_mask, CodebookMask, MaskWords,
    Refusal, ViewFields,
};
/// Wide-mask convergence — mint `lance_graph_contract::WideFieldMask`
/// straight from the view-stratum harvest. See `view_mask`'s module docs.
#[cfg(feature = "fieldmask")]
pub use view_mask::{codebook_wide_mask, mint_wide_mask, BasisMismatch, WideMaskError};
pub use recompute_dag::{MethodId, MethodKind, RecomputeDag};
pub use relations::{Relation, RelationMap, RelationParseError};
pub use triple::{member_of, model_of, parse_ndjson, ParseError, Triple};
