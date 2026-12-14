//! Value parity for `account.move`: what Odoo's PostgreSQL has, against what
//! the odoo-rs lift predicts.
//!
//! Two independent oracles meet here.
//!
//! - **The witness** is the column catalogue Odoo itself creates when it
//!   installs `account` into an empty database
//!   (`data/account.9cd6f090.pg_columns.tsv`). Nothing in odoo-rs writes it.
//! - **The prediction** is the lift of `account_move.py`
//!   ([`crate::compile_source`]) read through Odoo's storage conventions
//!   (`data/value/odoo_storage.conf`): which declarations become columns,
//!   and the columns the ORM adds itself.
//!
//! The conventions are configuration, not code: no Odoo knowledge is a Rust
//! literal here. Column types come from OGAR's adapter
//! (`ogar_adapter_postgres_ddl::postgres_type` on the lift,
//! `canonical_pg_data_type` on the witness), so a type the adapter maps
//! differently from Odoo surfaces as drift instead of being papered over.
//!
//! The output is inert: every witness column and every predicted column is
//! graded once, every disagreement is a typed slag fact naming the remedy
//! that would melt it, and the recall counts say how much of the witness the
//! prediction covers. It registers nothing and generates no Rust.

use std::collections::{BTreeMap, BTreeSet};

use ruff_spo_triplet::NoColumn;
use serde::Serialize;

use crate::closure::{Closure, DeclKind};
use crate::pinned_ore::ODOO_REV;

/// The PostgreSQL table of the model under comparison.
const TABLE: &str = "account_move";

/// The witness: Odoo's own `information_schema.columns` after installing `account`.
const WITNESS_TSV: &str = include_str!("../../../data/account.9cd6f090.pg_columns.tsv");

/// The storage conventions.
const CONVENTIONS: &str = include_str!("../../../data/value/odoo_storage.conf");

/// The lifted source.
const LIFT_SOURCE: &str = include_str!("../../../data/account_move_real.py");

/// The header the witness file must carry.
const WITNESS_HEADER: &str = "table\tcolumn\tdata_type\tis_nullable\tchar_max_length";

/// How one column came out of the comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Grade {
    /// Witnessed and predicted with the same type and nullability.
    Hit,
    /// The lift says this name has no column on the model's table, and the
    /// witness has none either.
    NoColumnExpected,
    /// Witnessed and predicted, with different types.
    TypeDrift,
    /// Witnessed and predicted with the same type, with different nullability.
    NullabilityDrift,
    /// Witnessed only; the closure declares the name as a field in a file
    /// other than the lifted one.
    DeclaredOutsideModelFile,
    /// Witnessed only; the lifted file itself declares the name, so the gap
    /// is the lift's (it produced no column for it).
    DeclaredInModelFile,
    /// Witnessed only; the closure declares no field of that name.
    ColumnNotInClosure,
    /// Predicted only; the witness has no such column.
    PredictedNotWitnessed,
}

/// Why a column or a prediction disagrees with the other oracle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum ValueSlagReason {
    /// Same column, different PostgreSQL type.
    TypeDrift,
    /// Same column and type, different nullability.
    NullabilityDrift,
    /// A witnessed column the closure declares outside the lifted file.
    DeclaredOutsideModelFile,
    /// A witnessed column declared in the lifted file, for which the lift
    /// predicted no column.
    DeclaredInModelFile,
    /// A witnessed column the closure does not declare at all.
    ColumnNotInClosure,
    /// A predicted column the witness lacks.
    PredictedNotWitnessed,
    /// An association whose kind has no row in the conventions.
    AssociationKindNotInConventions,
    /// Two predictions for one column name; the first is kept.
    DuplicatePrediction,
}

/// What would melt a slag fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum ValueRemedy {
    /// A new or extended predicate in the ruff ore / lift, so that the fact
    /// (a `required=` flag, a related field, a harvested type) is carried.
    RuffOreExtension,
    /// Harvest the source of the other models of the closure, not only the
    /// lifted file.
    HarvestBaseModels,
    /// Observe an installed registry: the column may come from an addon
    /// outside the declared closure or be made at run time.
    ObserveRegistry,
    /// A row in OGAR's type table, so the adapter maps the lifted type to what
    /// Odoo stores.
    OgarTypeRow,
    /// A row in `data/value/odoo_storage.conf`.
    ConventionRow,
}

/// One disagreement between the oracles, with the remedy that would melt it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ValueSlag {
    /// Which disagreement.
    pub reason: ValueSlagReason,
    /// What would melt it.
    pub remedy: ValueRemedy,
    /// The column (or lift item) it is about.
    pub column: String,
    /// The values on both sides, in words.
    pub detail: String,
}

/// One column, graded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ColumnRow {
    /// The column name.
    pub column: String,
    /// The grade.
    pub grade: Grade,
    /// The witness's raw `data_type`, when the witness has the column.
    pub witness: Option<String>,
    /// Whether the witness column is `NOT NULL`, when the witness has it.
    pub witness_not_null: Option<bool>,
    /// The predicted PostgreSQL type, when a column is predicted.
    pub predicted: Option<String>,
    /// Whether the predicted column is `NOT NULL`, when a column is predicted.
    pub predicted_not_null: Option<bool>,
    /// Where the prediction came from: `lift:attribute`,
    /// `lift:association:<kind>` or `conf:orm_column`; empty when none.
    pub source: String,
    /// For [`Grade::NoColumnExpected`], why the lift expects no column; else empty.
    pub note: String,
}

/// Counts that let a reader check nothing was added or dropped.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ValueCoverage {
    /// Witness columns of the table.
    pub witness_columns: usize,
    /// Distinct predicted columns.
    pub predicted_columns: usize,
    /// Lift items that expect no column and that the witness does not have.
    pub no_column_expected: usize,
    /// Rows graded [`Grade::Hit`].
    pub hit: usize,
    /// Rows graded [`Grade::TypeDrift`].
    pub type_drift: usize,
    /// Rows graded [`Grade::NullabilityDrift`].
    pub nullability_drift: usize,
    /// Rows graded [`Grade::DeclaredOutsideModelFile`].
    pub declared_outside_model_file: usize,
    /// Rows graded [`Grade::DeclaredInModelFile`].
    pub declared_in_model_file: usize,
    /// Rows graded [`Grade::ColumnNotInClosure`].
    pub column_not_in_closure: usize,
    /// Rows graded [`Grade::PredictedNotWitnessed`].
    pub predicted_not_witnessed: usize,
    /// Slag facts in all.
    pub slag: usize,
    /// (witness columns that have a prediction, witness columns).
    pub recall_names: (usize, usize),
    /// (rows graded `Hit`, witness columns).
    pub recall_exact: (usize, usize),
}

/// The reconciliation of one model's table.
#[derive(Debug, Clone, Serialize)]
pub struct ValueParity {
    /// The table compared.
    pub model: String,
    /// One row per distinct column of witness and prediction, sorted by column.
    pub rows: Vec<ColumnRow>,
    /// Every disagreement, sorted.
    pub slag: Vec<ValueSlag>,
    /// The counts.
    pub coverage: ValueCoverage,
}

/// The storage conventions read from `data/value/odoo_storage.conf`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Conventions {
    /// Columns the ORM adds to every model, as `(name, PG type)`, in file order.
    pub orm_columns: Vec<(String, String)>,
    /// Per association kind (`BelongsTo`, ...): the PG type of its column on
    /// the model's own table, or `None` when it lives elsewhere.
    pub associations: BTreeMap<String, Option<String>>,
    /// `(OGAR type, field option, PG type)`: an attribute of that type that
    /// carries that option is stored as that PG type instead of the adapter's
    /// default (`float` with `digits` is `NUMERIC`). Only options the IR carries
    /// can be named; see [`option_carried`].
    pub kwarg_types: Vec<(String, String, String)>,
}

impl Conventions {
    /// Parses the conventions text. `#` comments and blank lines are ignored.
    ///
    /// # Errors
    ///
    /// On any other line that is not `orm_column=<name>:<type>`,
    /// `association=<kind>:<type>|none` or `kwarg_type=<type>:<option>:<PG type>`
    /// with non-empty parts, on an association kind or a `kwarg_type`
    /// `(type, option)` pair given twice, and on a
    /// `kwarg_type` option the IR does not carry. A bad row is never skipped.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut out = Self::default();
        for (i, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let at = i + 1;
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| format!("conventions line {at}: no '=': {line:?}"))?;
            let (left, right) = value
                .split_once(':')
                .ok_or_else(|| format!("conventions line {at}: no ':' in {value:?}"))?;
            let (left, right) = (left.trim(), right.trim());
            if left.is_empty() || right.is_empty() {
                return Err(format!("conventions line {at}: empty part in {line:?}"));
            }
            match key.trim() {
                "orm_column" => out.orm_columns.push((left.to_string(), right.to_string())),
                "kwarg_type" => {
                    let (option, pg) = right.split_once(':').ok_or_else(|| {
                        format!("conventions line {at}: kwarg_type needs <type>:<option>:<PG type>")
                    })?;
                    let (option, pg) = (option.trim(), pg.trim());
                    if option.is_empty() || pg.is_empty() {
                        return Err(format!("conventions line {at}: empty part in {line:?}"));
                    }
                    if !KNOWN_OPTIONS.contains(&option) {
                        return Err(format!(
                            "conventions line {at}: option {option:?} is not one the IR carries ({KNOWN_OPTIONS:?})"
                        ));
                    }
                    if out
                        .kwarg_types
                        .iter()
                        .any(|(ty, opt, _)| ty == left && opt == option)
                    {
                        return Err(format!(
                            "conventions line {at}: kwarg_type {left}:{option} given twice"
                        ));
                    }
                    out.kwarg_types
                        .push((left.to_string(), option.to_string(), pg.to_string()));
                }
                "association" => {
                    let ty = (right != "none").then(|| right.to_string());
                    if out.associations.insert(left.to_string(), ty).is_some() {
                        return Err(format!(
                            "conventions line {at}: association {left} given twice"
                        ));
                    }
                }
                other => {
                    return Err(format!("conventions line {at}: unknown key {other:?}"));
                }
            }
        }
        Ok(out)
    }
}

/// The field options [`option_carried`] can read off an IR attribute, and so
/// the only ones a `kwarg_type` row may name.
const KNOWN_OPTIONS: [&str; 1] = ["digits"];

/// Whether the lifted attribute carries `option`, read from the lift or from
/// ruff's facts about the same source. The IR and ruff, not the conventions,
/// decide what can be read; a name outside [`KNOWN_OPTIONS`] is never carried.
fn option_carried(a: &ogar_vocab::Attribute, option: &str, ruff: &RuffFacts) -> bool {
    match option {
        "digits" => a.options.digits.is_some() || ruff.digits.contains(&a.name),
        _ => false,
    }
}

/// One witness column.
struct Witnessed {
    data_type: String,
    not_null: bool,
}

/// Where a prediction came from, for the remedy of its drift.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    /// A lifted attribute; `typed` is whether the lift carried a type name,
    /// `required_known` whether it carried `required=`.
    Attribute {
        typed: bool,
        required_known: bool,
    },
    Association,
    OrmColumn,
}

/// One predicted column.
struct Predicted {
    /// The lifted OGAR type name, lower-cased, for an attribute; else empty.
    ogar_type: String,
    pg_type: String,
    not_null: bool,
    origin: Origin,
    source: String,
}

fn parse_witness(tsv: &str) -> Result<BTreeMap<String, Witnessed>, String> {
    let mut lines = tsv.lines();
    if lines.next() != Some(WITNESS_HEADER) {
        return Err("witness: header is not the expected one".into());
    }
    let mut out = BTreeMap::new();
    for (i, line) in lines.enumerate() {
        let f: Vec<&str> = line.split('\t').collect();
        let [table, column, data_type, nullable, _len] = f[..] else {
            return Err(format!("witness row {}: {} fields, want 5", i + 2, f.len()));
        };
        if table != TABLE {
            continue;
        }
        let not_null = match nullable {
            "NO" => true,
            "YES" => false,
            other => return Err(format!("witness {column}: is_nullable {other:?}")),
        };
        let w = Witnessed {
            data_type: data_type.to_string(),
            not_null,
        };
        if out.insert(column.to_string(), w).is_some() {
            return Err(format!("witness: duplicate column {TABLE}.{column}"));
        }
    }
    if out.is_empty() {
        return Err(format!("witness: no column of table {TABLE}"));
    }
    Ok(out)
}

/// Reconciles the witness with the prediction. Pure and deterministic: no I/O.
///
/// `witness_tsv` is the catalogue file (only rows of table `account_move` are
/// read), `conventions` the text of `odoo_storage.conf`, `lifted` the
/// `account_move` class the lift produced, `ruff` what ruff establishes about
/// the same source's fields (see [`ruff_facts`]), `closure` the model's
/// committed declaration closure. Predictions are collected in the order lift
/// attributes, lift associations, convention `orm_column` rows; of two
/// predictions for one name the first is kept.
///
/// # Errors
///
/// When the witness or the conventions do not parse, or the witness has no
/// column of `account_move`.
pub fn parity(
    witness_tsv: &str,
    conventions: &str,
    lifted: &ogar_vocab::Class,
    ruff: &RuffFacts,
    closure: &Closure,
) -> Result<ValueParity, String> {
    let witness = parse_witness(witness_tsv)?;
    let conv = Conventions::parse(conventions)?;

    let Predictions {
        mut slag,
        predicted,
        no_column,
    } = predictions(lifted, ruff, &conv);

    // The lifted file's own fields: the closure records the model file's
    // attributes and bases, not its fields, so these come from the lift.
    let lifted_names: BTreeSet<&str> = lifted
        .attributes
        .iter()
        .map(|a| a.name.as_str())
        .chain(lifted.associations.iter().map(|a| a.name.as_str()))
        .collect();
    let names: BTreeSet<&String> = witness
        .keys()
        .chain(predicted.keys())
        .chain(no_column.keys().filter(|k| !witness.contains_key(*k)))
        .collect();

    let mut rows = Vec::with_capacity(names.len());
    for name in names {
        rows.push(grade_row(
            name,
            witness.get(name),
            predicted.get(name),
            &LiftFacts {
                no_column: &no_column,
                names: &lifted_names,
            },
            closure,
            &conv,
            &mut slag,
        ));
    }
    slag.sort();

    let count = |g: Grade| rows.iter().filter(|r| r.grade == g).count();
    let witness_columns = witness.len();
    let coverage = ValueCoverage {
        witness_columns,
        predicted_columns: predicted.len(),
        no_column_expected: count(Grade::NoColumnExpected),
        hit: count(Grade::Hit),
        type_drift: count(Grade::TypeDrift),
        nullability_drift: count(Grade::NullabilityDrift),
        declared_outside_model_file: count(Grade::DeclaredOutsideModelFile),
        declared_in_model_file: count(Grade::DeclaredInModelFile),
        column_not_in_closure: count(Grade::ColumnNotInClosure),
        predicted_not_witnessed: count(Grade::PredictedNotWitnessed),
        slag: slag.len(),
        recall_names: (
            rows.iter()
                .filter(|r| r.witness.is_some() && r.predicted.is_some())
                .count(),
            witness_columns,
        ),
        recall_exact: (count(Grade::Hit), witness_columns),
    };
    Ok(ValueParity {
        model: TABLE.to_string(),
        rows,
        slag,
        coverage,
    })
}

fn null_word(not_null: bool) -> &'static str {
    if not_null {
        "NOT NULL"
    } else {
        "nullable"
    }
}

/// The committed value-parity file's content, built from the committed inputs:
/// the witness, the conventions, the lifted `account_move_real.py` and the
/// committed closure.
///
/// # Errors
///
/// When the lift has no `account_move` class, the closure or the conventions
/// do not parse, the closure is not `account_move`'s at the pinned revision,
/// or the witness is malformed.
pub fn render() -> Result<String, String> {
    render_with(crate::closure::CLOSURE_JSON)
}

/// [`render`] with the closure given as JSON instead of the committed one, so
/// a harvest that has just written a new closure renders against it.
///
/// # Errors
///
/// As [`render`], for the given closure.
pub fn render_with(closure_json: &str) -> Result<String, String> {
    let lifted = crate::compile_source(LIFT_SOURCE)
        .into_iter()
        .find(|c| c.class.name == TABLE)
        .ok_or_else(|| format!("the lift of account_move_real.py has no class {TABLE}"))?;
    let closure: Closure =
        serde_json::from_str(closure_json).map_err(|e| format!("closure: {e}"))?;
    // The report names the pinned revision and model, so the closure it is
    // graded against must be theirs.
    if closure.model != TABLE || closure.source_commit != ODOO_REV {
        return Err(format!(
            "closure is for {} at {}, not {TABLE} at {ODOO_REV}",
            closure.model, closure.source_commit
        ));
    }
    let parity = parity(
        WITNESS_TSV,
        CONVENTIONS,
        &lifted.class,
        &ruff_facts(LIFT_SOURCE),
        &closure,
    )?;
    let doc = serde_json::json!({
        "source_commit": ODOO_REV,
        "witness": "data/account.9cd6f090.pg_columns.tsv",
        "conventions": "data/value/odoo_storage.conf",
        "lift": "data/account_move_real.py",
        "parity": parity,
    });
    Ok(serde_json::to_string_pretty(&sorted(doc)).map_err(|e| e.to_string())? + "\n")
}

/// `value` with every object's keys in sorted order, so the rendered file does
/// not depend on `serde_json`'s `preserve_order` feature.
fn sorted(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let ordered: BTreeMap<String, serde_json::Value> =
                map.into_iter().map(|(k, v)| (k, sorted(v))).collect();
            serde_json::Value::Object(ordered.into_iter().collect())
        }
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.into_iter().map(sorted).collect())
        }
        other => other,
    }
}

/// What ruff establishes about the fields of `account_move` in one source,
/// beyond what the lift carries.
#[derive(Debug, Clone, Default)]
pub struct RuffFacts {
    /// Fields with no column on the model's table, with the reason
    /// (`Field::no_column`: a relation, `store=False`, computed or related
    /// without `store=`, or a Binary kept as an attachment).
    pub no_column: BTreeMap<String, NoColumn>,
    /// Fields whose effective declaration sets `digits=` (`Field::digits`).
    pub digits: BTreeSet<String>,
}

/// Reads [`RuffFacts`] for `account_move` from `source`.
#[must_use]
pub fn ruff_facts(source: &str) -> RuffFacts {
    let mut facts = RuffFacts::default();
    for field in ruff_python_spo::extract_from_source(source)
        .models
        .into_iter()
        .filter(|m| m.name == TABLE)
        .flat_map(|m| m.fields)
    {
        if field.digits == Some(true) {
            facts.digits.insert(field.name.clone());
        }
        if let Some(reason) = field.no_column {
            facts.no_column.insert(field.name, reason);
        }
    }
    facts
}

/// The reason text of a ruff `no_column` fact: its serialized name.
fn ruff_reason(reason: NoColumn) -> String {
    serde_json::to_value(reason)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .map_or_else(
            || format!("{reason:?}"),
            |name| format!("ruff no_column: {name}"),
        )
}

/// The columns the lift and the conventions predict, the lift items that
/// expect no column (`name -> (reason, source)`), and the slag of building them.
struct Predictions {
    slag: Vec<ValueSlag>,
    predicted: BTreeMap<String, Predicted>,
    no_column: BTreeMap<String, (String, String)>,
}

/// Collects the predictions in the order lift attributes, lift associations,
/// convention `orm_column` rows; of two predictions for one name the first is
/// kept and the second becomes a `DuplicatePrediction` slag fact.
#[allow(clippy::too_many_lines)] // one linear case analysis, like ore_crosswalk::crosswalk_with_closure
fn predictions(lifted: &ogar_vocab::Class, ruff: &RuffFacts, conv: &Conventions) -> Predictions {
    let mut slag: Vec<ValueSlag> = Vec::new();
    let mut predicted: BTreeMap<String, Predicted> = BTreeMap::new();
    // name -> (reason, source) for lift items that expect no column.
    let mut no_column: BTreeMap<String, (String, String)> = BTreeMap::new();

    let predict = |name: &str,
                   p: Predicted,
                   slag: &mut Vec<ValueSlag>,
                   predicted: &mut BTreeMap<String, Predicted>| {
        if predicted.contains_key(name) {
            slag.push(ValueSlag {
                reason: ValueSlagReason::DuplicatePrediction,
                remedy: ValueRemedy::ConventionRow,
                column: name.to_string(),
                detail: format!("{} predicts a column already predicted", p.source),
            });
        } else {
            predicted.insert(name.to_string(), p);
        }
    };

    for a in &lifted.attributes {
        let non_stored_compute = lifted
            .computed_fields
            .iter()
            .any(|c| c.field == a.name && !c.stored);
        if non_stored_compute {
            no_column.insert(
                a.name.clone(),
                ("non-stored compute".into(), "lift:attribute".into()),
            );
            continue;
        }
        // The lift knows only the non-stored compute; ruff also establishes
        // related, `store=False` and attachment fields as columnless.
        if let Some(reason) = ruff.no_column.get(&a.name) {
            no_column.insert(a.name.clone(), (ruff_reason(*reason), "ruff:field".into()));
            continue;
        }
        let required = a.options.required;
        let ogar_type = a.type_name.as_deref().unwrap_or("").to_ascii_lowercase();
        let by_option = conv
            .kwarg_types
            .iter()
            .find(|(t, option, _)| *t == ogar_type && option_carried(a, option, ruff))
            .map(|(_, _, pg)| pg.clone());
        predict(
            &a.name,
            Predicted {
                pg_type: by_option.unwrap_or_else(|| {
                    ogar_adapter_postgres_ddl::postgres_type(a.type_name.as_deref()).to_string()
                }),
                ogar_type,
                not_null: required == Some(true),
                origin: Origin::Attribute {
                    typed: a.type_name.is_some(),
                    required_known: required.is_some(),
                },
                source: "lift:attribute".into(),
            },
            &mut slag,
            &mut predicted,
        );
    }

    for s in &lifted.associations {
        let kind = format!("{:?}", s.kind);
        let source = format!("lift:association:{kind}");
        // A computed association is a column only when stored, exactly like a
        // computed attribute above.
        let non_stored_compute = lifted
            .computed_fields
            .iter()
            .any(|c| c.field == s.name && !c.stored);
        if non_stored_compute {
            no_column.insert(s.name.clone(), ("non-stored compute".into(), source));
            continue;
        }
        match conv.associations.get(&kind) {
            None => slag.push(ValueSlag {
                reason: ValueSlagReason::AssociationKindNotInConventions,
                remedy: ValueRemedy::ConventionRow,
                column: s.name.clone(),
                detail: format!("association kind {kind} has no row in the conventions"),
            }),
            Some(None) => {
                no_column.insert(
                    s.name.clone(),
                    (format!("association kind has no column: {kind}"), source),
                );
            }
            Some(Some(_)) if ruff.no_column.contains_key(&s.name) => {
                no_column.insert(
                    s.name.clone(),
                    (ruff_reason(ruff.no_column[&s.name]), "ruff:field".into()),
                );
            }
            Some(Some(ty)) => predict(
                &s.name,
                Predicted {
                    ogar_type: String::new(),
                    pg_type: ty.clone(),
                    // `optional: Some(false)` is the lift's `required=True` on
                    // a Many2one (OGAR project_odoo_fields).
                    not_null: s.optional == Some(false),
                    origin: Origin::Association,
                    source,
                },
                &mut slag,
                &mut predicted,
            ),
        }
    }

    for (name, ty) in &conv.orm_columns {
        predict(
            name,
            Predicted {
                ogar_type: String::new(),
                pg_type: ty.clone(),
                not_null: name == "id",
                origin: Origin::OrmColumn,
                source: "conf:orm_column".into(),
            },
            &mut slag,
            &mut predicted,
        );
    }
    Predictions {
        slag,
        predicted,
        no_column,
    }
}

/// What the lift says about names it predicts no column for.
struct LiftFacts<'a> {
    /// Names the lift expects no column for, with the reason and the source.
    no_column: &'a BTreeMap<String, (String, String)>,
    /// The lifted class's own attribute and association names.
    names: &'a BTreeSet<&'a str>,
}

/// Grades one column name against both oracles, pushing its slag facts.
#[allow(clippy::too_many_lines)] // one linear case analysis, like ore_crosswalk::crosswalk_with_closure
fn grade_row(
    name: &str,
    w: Option<&Witnessed>,
    p: Option<&Predicted>,
    lift: &LiftFacts<'_>,
    closure: &Closure,
    conv: &Conventions,
    slag: &mut Vec<ValueSlag>,
) -> ColumnRow {
    let canon = w.map(|w| ogar_adapter_postgres_ddl::canonical_pg_data_type(&w.data_type));
    let mut row = ColumnRow {
        column: name.to_string(),
        grade: Grade::Hit,
        witness: w.map(|w| w.data_type.clone()),
        witness_not_null: w.map(|w| w.not_null),
        predicted: p.map(|p| p.pg_type.clone()),
        predicted_not_null: p.map(|p| p.not_null),
        source: p.map_or_else(String::new, |p| p.source.clone()),
        note: String::new(),
    };
    match (w, p, canon) {
        (Some(w), Some(p), Some(canon)) => {
            if canon != p.pg_type {
                row.grade = Grade::TypeDrift;
                // A kwarg_type row that would yield the witnessed type
                // means the deciding option was not carried by the lift.
                let deciding = conv
                    .kwarg_types
                    .iter()
                    .find(|(t, _, pg)| *t == p.ogar_type && *pg == canon)
                    .map(|(_, option, _)| option.clone());
                let (remedy, why) = match (p.origin, &deciding) {
                    (Origin::Attribute { .. }, Some(option)) => (
                        ValueRemedy::RuffOreExtension,
                        format!("; the lift does not carry `{option}=`, which makes it {canon}"),
                    ),
                    (Origin::Attribute { typed: true, .. }, None) => {
                        (ValueRemedy::OgarTypeRow, String::new())
                    }
                    (Origin::Attribute { typed: false, .. }, None) => (
                        ValueRemedy::RuffOreExtension,
                        "; the lift carries no type".to_string(),
                    ),
                    (Origin::Association | Origin::OrmColumn, _) => {
                        (ValueRemedy::ConventionRow, String::new())
                    }
                };
                slag.push(ValueSlag {
                    reason: ValueSlagReason::TypeDrift,
                    remedy,
                    column: name.to_string(),
                    detail: format!(
                        "witness {canon} ({}), predicted {}{why}",
                        w.data_type, p.pg_type
                    ),
                });
            }
            if w.not_null != p.not_null {
                if row.grade == Grade::Hit {
                    row.grade = Grade::NullabilityDrift;
                }
                slag.push(ValueSlag {
                    reason: ValueSlagReason::NullabilityDrift,
                    remedy: match p.origin {
                        // `required=` is not carried on attributes left
                        // unset, nor on associations at all.
                        Origin::Attribute {
                            required_known: false,
                            ..
                        }
                        | Origin::Association
                            if !p.not_null =>
                        {
                            ValueRemedy::RuffOreExtension
                        }
                        _ => ValueRemedy::ConventionRow,
                    },
                    column: name.to_string(),
                    detail: format!(
                        "witness {}, predicted {}{}",
                        null_word(w.not_null),
                        null_word(p.not_null),
                        if matches!(p.origin, Origin::Association) && !p.not_null {
                            "; the lift does not carry `required=` on an association"
                        } else if matches!(
                            p.origin,
                            Origin::Attribute {
                                required_known: false,
                                ..
                            }
                        ) && !p.not_null
                        {
                            "; the lift does not carry `required=`"
                        } else {
                            ""
                        }
                    ),
                });
            }
        }
        (Some(_), None, _) => {
            let mut paths: Vec<String> = closure
                .declarations(name)
                .into_iter()
                .filter(|d| d.kind == DeclKind::Field)
                .map(|d| d.path)
                .collect();
            paths.sort();
            paths.dedup();
            let lift_note = lift
                .no_column
                .get(name)
                .map_or_else(String::new, |(reason, _)| {
                    format!("; lift expects no column: {reason}")
                });
            // The lift declaring the name and still predicting no column is the
            // lift's gap, whoever else declares it. Otherwise an external
            // declaration points at the base models.
            let lifted_has = lift.names.contains(name);
            let external = paths.iter().any(|p| *p != closure.model_file);
            let in_model_file = lifted_has || paths.contains(&closure.model_file);
            if !in_model_file && !external {
                row.grade = Grade::ColumnNotInClosure;
                slag.push(ValueSlag {
                    reason: ValueSlagReason::ColumnNotInClosure,
                    remedy: ValueRemedy::ObserveRegistry,
                    column: name.to_string(),
                    detail: format!("no field of this name in the closure{lift_note}"),
                });
            } else if lifted_has || !external {
                // Declared in the file the lift read: harvesting other models
                // would not help, the lift itself produced no column.
                row.grade = Grade::DeclaredInModelFile;
                slag.push(ValueSlag {
                    reason: ValueSlagReason::DeclaredInModelFile,
                    remedy: ValueRemedy::RuffOreExtension,
                    column: name.to_string(),
                    detail: format!(
                        "declared in the lifted file {}{lift_note}",
                        closure.model_file
                    ),
                });
            } else {
                row.grade = Grade::DeclaredOutsideModelFile;
                slag.push(ValueSlag {
                    reason: ValueSlagReason::DeclaredOutsideModelFile,
                    remedy: ValueRemedy::HarvestBaseModels,
                    column: name.to_string(),
                    detail: format!("declared in {}{lift_note}", paths.join(", ")),
                });
            }
        }
        (None, Some(p), _) => {
            row.grade = Grade::PredictedNotWitnessed;
            slag.push(ValueSlag {
                reason: ValueSlagReason::PredictedNotWitnessed,
                remedy: ValueRemedy::RuffOreExtension,
                column: name.to_string(),
                detail: format!(
                    "predicted {} from {}, not in the witness",
                    p.pg_type, p.source
                ),
            });
        }
        _ => {
            // Neither oracle has a column: the lift says there is none.
            row.grade = Grade::NoColumnExpected;
            if let Some((reason, source)) = lift.no_column.get(name) {
                row.note.clone_from(reason);
                row.source.clone_from(source);
            }
        }
    }
    row
}
