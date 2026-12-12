//! The class proposer: inert groups of fields that share a witness.
//!
//! An Odoo model that mixes many concerns should not become one ON class. The
//! split falls out of shared witnesses: fields of one model that are produced
//! by the same method, or whose values depend on the same fields, belong
//! together. The crosswalk's field facts become rows of categorical codes; a
//! group is every set of two or more rows of one model that share a witness
//! value.
//!
//! A proposal is a claim bound to its witness. Its truth comes from the oracle
//! trace, not from the rows: the translator of `lance-graph-arm-discovery`
//! turns "in how many compared cases do all members co-vary" into an integer
//! NARS truth. A proposal the trace does not cover has no truth.
//!
//! Nothing here registers, mints or applies anything: the classid and its DO
//! calls belong to the DT64 registry, never to a proposer. A proposal is not a
//! compiled, generated or verified Odoo class.
//!
//! # Provenance
//!
//! Ported from `zammad-rs` `crates/rails-codegraph/src/class_proposer.rs`
//! (the Zammad original, copied 1:1 into `openproject-nexgen-rs`
//! `crates/op-codegen-pipeline/src/class_proposer.rs` with only a provenance
//! block added). The grouping, the support floor, the placement identity, the
//! oracle verdicts and the truth translation are the original's. Every
//! difference:
//!
//! 1. Rows come from [`crate::ore_crosswalk::FieldFact`] (ruff ore of an Odoo
//!    model) instead of the Rails crosswalk's attribute facts.
//! 2. The features are `model`, `emitter`, `permission`, `guard` and `reads`.
//!    The Rails `block` feature has no Odoo counterpart and is dropped.
//! 3. A feature can hold several values per row. `emitter` does: a field
//!    produced by a compute method and by an onchange method is a member of
//!    both emitter groups, and the row keeps both values. The original keeps
//!    one value per feature.
//! 4. A feature whose value the ore does not hold has no code at all and is
//!    counted as not harvested (`permission`, `guard`). The original's code 0
//!    ("none") means "absent", and an absent Odoo permission would read as
//!    "no permission", which the ore does not say.
//! 5. The oracle trace records, per case, which fields changed between two
//!    recorded steps (`changed`), where the original records which attributes
//!    were writable. The verdict logic is unchanged: members co-vary in a case
//!    when all listed members changed or none did.
//! 6. The JSON output adds a `rows` table with every witness value of every
//!    row, so an emitter that is in no proposal (its group is below the
//!    support floor) is still visible, and its provenance names the Odoo and
//!    ruff revisions.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use lance_graph_arm_discovery::translator::{arm_to_truth_u8, CandidateTriple};
use lance_graph_arm_discovery::{ndjson::to_ndjson, translator::arm_to_nars, CandidateRule};
use serde::{Deserialize, Serialize};

use crate::ore_crosswalk::{FieldFact, Known, OreCrosswalk};

const FEATURES: [&str; 5] = ["model", "emitter", "permission", "guard", "reads"];
const MODEL: usize = 0;
const EMITTER: usize = 1;
const PERMISSION: usize = 2;
const GUARD: usize = 3;
const READS: usize = 4;
/// The features that can bind fields together, in the order proposals sort.
const WITNESSES: [usize; 4] = [EMITTER, PERMISSION, GUARD, READS];
const PREDICATE: &str = "shares_witness";

/// The proposer's two parameters and the optional oracle trace.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProposerConfig {
    /// Members a group needs to be proposed (at least 2 count anyway).
    pub min_support: u32,
    /// The NARS evidence constant of the truth translation; at least 1.
    pub k: u32,
}

impl ProposerConfig {
    fn validate(&self) -> Result<(), String> {
        if self.k == 0 {
            return Err("class-proposer: k must be at least 1".into());
        }
        if self.min_support == 0 {
            return Err("class-proposer: min_support must be at least 1".into());
        }
        Ok(())
    }
}

/// The feature and value a proposal's members share.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Witness {
    pub feature: String,
    pub value: String,
    pub code: u32,
}

/// An integer NARS truth.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Truth {
    pub frequency: u8,
    pub confidence: u8,
}

/// The counts the truth was translated from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Evidence {
    /// Compared cases in which all members co-vary.
    pub cooccur: u32,
    /// Cases that list two or more members.
    pub antecedent_count: u32,
    /// Cases in the trace.
    pub window: u32,
}

/// What the oracle trace says about a proposal's members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Oracle {
    /// In every case that lists two or more members, all changed or none did.
    CoVaries {
        compared_cases: usize,
    },
    /// In `case`, the first of `compared - co_varying` such cases, some members
    /// changed and some did not.
    Diverges {
        case: String,
        contract: String,
        members: Vec<(String, bool)>,
        compared: usize,
        co_varying: usize,
    },
    NotCovered {
        why: String,
    },
}

impl Oracle {
    /// The verdict's name in the JSON output.
    #[must_use]
    pub fn verdict(&self) -> &'static str {
        match self {
            Self::CoVaries { .. } => "co-varies",
            Self::Diverges { .. } => "diverges",
            Self::NotCovered { .. } => "not covered",
        }
    }

    fn detail(&self) -> serde_json::Value {
        match self {
            Self::CoVaries { compared_cases } => {
                serde_json::json!({ "compared_cases": compared_cases })
            }
            Self::Diverges {
                case,
                contract,
                members,
                compared,
                co_varying,
            } => serde_json::json!({
                "case": case,
                "contract": contract,
                "compared_cases": compared,
                "co_varying_cases": co_varying,
                "members": members
                    .iter()
                    .map(|(m, c)| serde_json::json!({ "member": m, "changed": c }))
                    .collect::<Vec<_>>(),
            }),
            Self::NotCovered { why } => serde_json::json!({ "why": why }),
        }
    }
}

/// One inert group of fields of one model that share a witness value.
#[derive(Debug, Clone)]
pub struct ClassProposal {
    pub id: String,
    pub model: String,
    pub witness: Witness,
    /// `model.field`, in field order.
    pub members: Vec<String>,
    /// From the oracle evidence; `None` when the trace does not cover the proposal.
    pub truth: Option<Truth>,
    pub evidence: Option<Evidence>,
    /// `None` when no oracle trace is given.
    pub oracle: Option<Oracle>,
}

/// Where every field row of one model went.
#[derive(Debug, Clone, Serialize)]
pub struct ModelPlacement {
    pub model: String,
    pub rows: usize,
    /// Rows that are a member of at least one proposal, each counted once.
    pub clustered: usize,
    /// The first proposal each clustered row is a member of.
    pub first_in: BTreeMap<String, String>,
    pub unclustered: Vec<String>,
}

/// What the oracle trace covered.
#[derive(Debug, Clone, Default, Serialize)]
pub struct OracleCoverage {
    pub trace: String,
    pub cases: usize,
    /// Cases whose contract is not the crosswalk's model.
    pub cases_without_model: usize,
    /// Fields the trace records, across all cases.
    pub fields_observed: Vec<String>,
    /// Proposals per `<witness feature>/<verdict>`.
    pub verdicts: BTreeMap<String, usize>,
}

/// Counts that let a reader check the proposer added and dropped nothing.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ProposerCoverage {
    /// Field facts the crosswalk produced.
    pub fields_classified: usize,
    pub rows: usize,
    /// Rows whose permission the ore does not hold.
    pub permission_not_harvested: usize,
    /// Rows whose guard the ore does not hold.
    pub guard_not_harvested: usize,
    /// Witness values across all rows, per feature.
    pub values_per_feature: BTreeMap<String, usize>,
    pub models: usize,
    pub proposals: usize,
    pub proposals_by_feature: BTreeMap<String, usize>,
    pub unclustered: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oracle: Option<OracleCoverage>,
}

/// The proposer's output for one crosswalk.
#[derive(Debug, Clone)]
pub struct ClassProposals {
    pub config: ProposerConfig,
    /// Per feature, its dictionary: the value of every code.
    pub dictionaries: Vec<(String, Vec<String>)>,
    pub proposals: Vec<ClassProposal>,
    pub models: Vec<ModelPlacement>,
    pub rows: Vec<RowView>,
    pub coverage: ProposerCoverage,
    ndjson: String,
}

/// One row as the output shows it: every witness value, by feature.
#[derive(Debug, Clone, Serialize)]
pub struct RowView {
    pub label: String,
    pub emitter: Vec<String>,
    pub reads: Vec<String>,
    /// The permission as the crosswalk knows it: `NotHarvested`, or the
    /// known groups (an empty list is a known "no groups").
    pub permission: Known<Vec<String>>,
    /// The write guard as the crosswalk knows it.
    pub guard: Known<String>,
}

struct Dictionary {
    values: Vec<String>,
    at: HashMap<String, u32>,
}

impl Dictionary {
    fn new() -> Self {
        Self {
            values: vec!["none".to_string()],
            at: HashMap::new(),
        }
    }

    /// Codes are assigned in first-seen order; 0 is reserved and never used for
    /// a harvested value.
    fn code(&mut self, value: &str) -> u32 {
        if let Some(&c) = self.at.get(value) {
            return c;
        }
        let c = u32::try_from(self.values.len()).unwrap_or(u32::MAX);
        self.values.push(value.to_string());
        self.at.insert(value.to_string(), c);
        c
    }
}

struct Row {
    label: String,
    field: String,
    model: String,
    /// Per feature, the codes of the row's values (empty: no value).
    codes: [Vec<u32>; 5],
    permission: Known<Vec<String>>,
    guard: Known<String>,
}

fn build_rows(
    facts: &[FieldFact],
    dicts: &mut [Dictionary; 5],
    coverage: &mut ProposerCoverage,
) -> Vec<Row> {
    coverage.fields_classified = facts.len();
    let mut rows = Vec::new();
    for f in facts {
        let mut codes: [Vec<u32>; 5] = Default::default();
        codes[MODEL].push(dicts[MODEL].code(&f.model));
        for e in &f.emitters {
            codes[EMITTER].push(dicts[EMITTER].code(&e.witness()));
        }
        match &f.permission {
            Known::Known(groups) if !groups.is_empty() => {
                codes[PERMISSION].push(dicts[PERMISSION].code(&groups.join(",")));
            }
            Known::Known(_) => {}
            Known::NotHarvested => coverage.permission_not_harvested += 1,
        }
        match &f.guard {
            Known::Known(g) => codes[GUARD].push(dicts[GUARD].code(g)),
            Known::NotHarvested => coverage.guard_not_harvested += 1,
        }
        if !f.depends_on.is_empty() {
            codes[READS].push(dicts[READS].code(&f.depends_on.join(",")));
        }
        for (feature, c) in codes.iter().enumerate().skip(1) {
            *coverage
                .values_per_feature
                .entry(FEATURES[feature].to_string())
                .or_default() += c.len();
        }
        rows.push(Row {
            label: format!("{}.{}", f.model, f.field),
            field: f.field.clone(),
            model: f.model.clone(),
            codes,
            permission: f.permission.clone(),
            guard: f.guard.clone(),
        });
    }
    coverage.rows = rows.len();
    rows
}

/// `(model code, witness feature, witness code)`.
type GroupKey = (u32, usize, u32);

/// Groups the rows of the crosswalk's field facts by shared witness and, when a
/// trace is given, takes each group's truth from it.
///
/// # Errors
///
/// When the configuration is invalid, when a count identity does not hold, or
/// when the trace does not parse.
#[allow(clippy::too_many_lines)]
pub fn propose(
    crosswalk: &OreCrosswalk,
    config: &ProposerConfig,
    trace: Option<(&str, &str)>,
) -> Result<ClassProposals, String> {
    config.validate()?;
    let mut dicts: [Dictionary; 5] = std::array::from_fn(|_| Dictionary::new());
    let mut coverage = ProposerCoverage::default();
    let rows = build_rows(&crosswalk.facts, &mut dicts, &mut coverage);
    if coverage.fields_classified != coverage.rows {
        return Err(format!(
            "class-proposer: {} fields != {} rows",
            coverage.fields_classified, coverage.rows
        ));
    }
    let emitters_in_rows: usize = rows.iter().map(|r| r.codes[EMITTER].len()).sum();
    if emitters_in_rows != crosswalk.coverage.emitters_kept {
        return Err(format!(
            "class-proposer: {emitters_in_rows} emitter values in rows != {} emitters the crosswalk kept",
            crosswalk.coverage.emitters_kept
        ));
    }

    let mut rows_of: BTreeMap<GroupKey, Vec<usize>> = BTreeMap::new();
    for (at, row) in rows.iter().enumerate() {
        for feature in WITNESSES {
            for &code in &row.codes[feature] {
                rows_of
                    .entry((row.codes[MODEL][0], feature, code))
                    .or_default()
                    .push(at);
            }
        }
    }
    let floor = config.min_support.max(2) as usize;
    let mut groups: Vec<(&GroupKey, &Vec<usize>)> =
        rows_of.iter().filter(|(_, m)| m.len() >= floor).collect();
    let name_of = |key: &GroupKey| dicts[MODEL].values[key.0 as usize].clone();
    groups.sort_by_key(|(k, _)| (name_of(k), k.1, k.2));

    let mut proposals = Vec::new();
    let mut member_rows: Vec<&Vec<usize>> = Vec::new();
    for (key, members) in groups {
        proposals.push(ClassProposal {
            id: format!("P{}", proposals.len() + 1),
            model: name_of(key),
            witness: Witness {
                feature: FEATURES[key.1].to_string(),
                value: dicts[key.1].values[key.2 as usize].clone(),
                code: key.2,
            },
            members: members.iter().map(|&m| rows[m].label.clone()).collect(),
            truth: None,
            evidence: None,
            oracle: None,
        });
        member_rows.push(members);
    }
    coverage.proposals = proposals.len();
    for p in &proposals {
        *coverage
            .proposals_by_feature
            .entry(p.witness.feature.clone())
            .or_default() += 1;
    }

    let mut triples = Vec::new();
    if let Some((shown, text)) = trace {
        coverage.oracle = Some(check_oracle(
            shown,
            text,
            &crosswalk.model,
            &rows,
            &mut proposals,
            &member_rows,
            config.k,
        )?);
        for p in &proposals {
            if let Some(e) = &p.evidence {
                let rule = CandidateRule {
                    antecedent: Vec::new(),
                    consequent: Vec::new(),
                    cooccur: e.cooccur,
                    antecedent_count: e.antecedent_count,
                    window: e.window,
                };
                let t = arm_to_nars(&rule, config.k);
                triples.push(CandidateTriple {
                    s: format!(
                        "model={}&{}={}",
                        p.model, p.witness.feature, p.witness.value
                    ),
                    p: PREDICATE.to_string(),
                    o: "change_together".to_string(),
                    f: t.frequency,
                    c: t.confidence,
                });
            }
        }
    }

    let models = placements(&rows, &proposals)?;
    coverage.models = models.len();
    coverage.unclustered = models.iter().map(|m| m.unclustered.len()).sum();
    let value = |feature: usize, code: u32| dicts[feature].values[code as usize].clone();
    let row_views = rows
        .iter()
        .map(|r| RowView {
            label: r.label.clone(),
            emitter: r.codes[EMITTER]
                .iter()
                .map(|&c| value(EMITTER, c))
                .collect(),
            reads: r.codes[READS].iter().map(|&c| value(READS, c)).collect(),
            permission: r.permission.clone(),
            guard: r.guard.clone(),
        })
        .collect();
    Ok(ClassProposals {
        config: config.clone(),
        dictionaries: FEATURES
            .iter()
            .zip(&dicts)
            .map(|(n, d)| ((*n).to_string(), d.values.clone()))
            .collect(),
        proposals,
        models,
        rows: row_views,
        coverage,
        ndjson: to_ndjson(&triples),
    })
}

/// Every row of a model is a member of a proposal or listed as unclustered,
/// once. A row in several proposals is placed in the first.
fn placements(rows: &[Row], proposals: &[ClassProposal]) -> Result<Vec<ModelPlacement>, String> {
    let mut by_model: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
    for row in rows {
        by_model.entry(row.model.as_str()).or_default().push(row);
    }
    let mut out = Vec::new();
    for (model, model_rows) in by_model {
        let mut first_in: BTreeMap<String, String> = BTreeMap::new();
        for p in proposals.iter().filter(|p| p.model == model) {
            for member in &p.members {
                first_in
                    .entry(member.clone())
                    .or_insert_with(|| p.id.clone());
            }
        }
        let unclustered: Vec<String> = model_rows
            .iter()
            .filter(|r| !first_in.contains_key(&r.label))
            .map(|r| r.label.clone())
            .collect();
        if model_rows.len() != first_in.len() + unclustered.len() {
            return Err(format!(
                "class-proposer: {model}: {} rows != {} clustered + {} unclustered",
                model_rows.len(),
                first_in.len(),
                unclustered.len()
            ));
        }
        out.push(ModelPlacement {
            model: model.to_string(),
            rows: model_rows.len(),
            clustered: first_in.len(),
            first_in,
            unclustered,
        });
    }
    Ok(out)
}

#[derive(Deserialize)]
struct Trace {
    cases: Vec<TraceCase>,
}

#[derive(Deserialize)]
struct TraceCase {
    contract: String,
    name: String,
    changed: BTreeMap<String, bool>,
}

/// Checks every proposal against the trace: in each case whose contract is the
/// proposal's model, the members the trace lists must all have changed or none.
///
/// Members are matched to a case by field name.
#[allow(clippy::too_many_lines)]
fn check_oracle(
    shown: &str,
    text: &str,
    model: &str,
    rows: &[Row],
    proposals: &mut [ClassProposal],
    member_rows: &[&Vec<usize>],
    k: u32,
) -> Result<OracleCoverage, String> {
    let trace: Trace = serde_json::from_str(text).map_err(|e| format!("{shown}: {e}"))?;
    let fields_observed: BTreeSet<String> = trace
        .cases
        .iter()
        .flat_map(|c| c.changed.keys().cloned())
        .collect();
    let mut coverage = OracleCoverage {
        trace: shown.to_string(),
        cases: trace.cases.len(),
        cases_without_model: trace.cases.iter().filter(|c| c.contract != model).count(),
        fields_observed: fields_observed.into_iter().collect(),
        verdicts: BTreeMap::new(),
    };
    let window = u32::try_from(trace.cases.len()).unwrap_or(u32::MAX);
    for (proposal, members) in proposals.iter_mut().zip(member_rows) {
        let cases: Vec<&TraceCase> = trace
            .cases
            .iter()
            .filter(|c| c.contract == proposal.model)
            .collect();
        let verdict = if cases.is_empty() {
            Oracle::NotCovered {
                why: "no case of the trace has this model as its contract".into(),
            }
        } else {
            let mut compared = 0;
            let mut co_varying = 0;
            let mut first_divergence = None;
            for case in cases {
                let values: Vec<(String, bool)> = members
                    .iter()
                    .map(|&m| &rows[m])
                    .filter_map(|r| case.changed.get(&r.field).map(|&c| (r.label.clone(), c)))
                    .collect();
                if values.len() < 2 {
                    continue;
                }
                compared += 1;
                if values.iter().all(|(_, c)| *c == values[0].1) {
                    co_varying += 1;
                } else if first_divergence.is_none() {
                    first_divergence = Some((case.name.clone(), case.contract.clone(), values));
                }
            }
            match first_divergence {
                _ if compared == 0 => Oracle::NotCovered {
                    why: "no case lists two members of the proposal".into(),
                },
                None => Oracle::CoVaries {
                    compared_cases: compared,
                },
                Some((case, contract, members)) => Oracle::Diverges {
                    case,
                    contract,
                    members,
                    compared,
                    co_varying,
                },
            }
        };
        let (compared, co_varying) = match &verdict {
            Oracle::CoVaries { compared_cases } => (*compared_cases, *compared_cases),
            Oracle::Diverges {
                compared,
                co_varying,
                ..
            } => (*compared, *co_varying),
            Oracle::NotCovered { .. } => (0, 0),
        };
        if compared > 0 {
            let evidence = Evidence {
                cooccur: u32::try_from(co_varying).unwrap_or(u32::MAX),
                antecedent_count: u32::try_from(compared).unwrap_or(u32::MAX),
                window,
            };
            let t = arm_to_truth_u8(
                &CandidateRule {
                    antecedent: Vec::new(),
                    consequent: Vec::new(),
                    cooccur: evidence.cooccur,
                    antecedent_count: evidence.antecedent_count,
                    window,
                },
                k,
            );
            proposal.truth = Some(Truth {
                frequency: t.frequency,
                confidence: t.confidence,
            });
            proposal.evidence = Some(evidence);
        }
        *coverage
            .verdicts
            .entry(format!(
                "{}/{}",
                proposal.witness.feature,
                verdict.verdict()
            ))
            .or_default() += 1;
        proposal.oracle = Some(verdict);
    }
    Ok(coverage)
}

impl ClassProposals {
    /// The rules behind the proposals as arm-discovery ndjson, predicate
    /// `shares_witness`.
    #[must_use]
    pub fn ndjson(&self) -> &str {
        &self.ndjson
    }

    /// The proposals as JSON. `provenance` names the source and extractor
    /// revisions; it is copied into the output unchanged.
    #[must_use]
    pub fn to_json(&self, provenance: &serde_json::Value) -> serde_json::Value {
        let proposals: Vec<serde_json::Value> = self
            .proposals
            .iter()
            .map(|p| {
                let uncovered = Oracle::NotCovered {
                    why: "no oracle trace is given".into(),
                };
                let o = p.oracle.as_ref().unwrap_or(&uncovered);
                serde_json::json!({
                    "kind": "class_split_candidate",
                    "id": p.id,
                    "model": p.model,
                    "witness": p.witness,
                    "members": p.members,
                    "truth": p.truth,
                    "evidence": p.evidence,
                    "oracle": o.verdict(),
                    "oracle_detail": o.detail(),
                    "evidence_class": "SOURCE_STRUCTURE",
                    "applied": false,
                })
            })
            .collect();
        serde_json::json!({
            "tool": "od-ontology class_proposer",
            "kind": "class_proposals",
            "applied": false,
            "provenance": provenance,
            "config": self.config,
            "identity": "fields classified == rows; emitter values in rows == emitters the crosswalk kept; per model, rows == clustered + unclustered; truth only where the oracle compared cases",
            "coverage": self.coverage,
            "dictionaries": self
                .dictionaries
                .iter()
                .map(|(n, v)| (n.clone(), serde_json::json!(v)))
                .collect::<serde_json::Map<_, _>>(),
            "proposals": proposals,
            "models": self.models,
            "rows": self.rows,
        })
    }
}
