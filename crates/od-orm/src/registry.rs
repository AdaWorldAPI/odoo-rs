//! What Odoo's registry declares of each field, read from the table that
//! `scripts/oracle/export_registry.py` writes.

use std::collections::BTreeMap;

use ruff_python_polyfill::{FieldType, Value};

/// The values a one2many's lines must have: field, accepted values.
pub type Leaves = Vec<(String, Vec<serde_json::Value>)>;

/// A field as the registry has it.
#[derive(Debug, Clone, Default)]
pub struct Field {
    pub name: String,
    pub kind: String,
    /// The model a relation leads to.
    pub comodel: String,
    /// For a one2many, the field of the comodel that leads back.
    pub inverse_name: String,
    /// For a one2many, which records are its lines. `Err` holds a domain this crate does not read.
    pub domain: Option<Result<Leaves, String>>,
    pub related: Vec<String>,
    /// The method that computes it.
    pub compute: String,
    pub stored: bool,
    /// Computed, but a given value is kept.
    pub editable: bool,
    /// Decimal places of a float; `None` keeps every digit.
    pub digits: Option<i64>,
    pub currency_field: String,
    /// Kept once per company.
    pub company_dependent: bool,
    /// For a stored many2many: its table, the column of this model and that of
    /// the comodel.
    pub relation: Option<(String, String, String)>,
    /// The value a new record gets. `Err` holds what only Odoo can compute.
    pub default: Option<Result<serde_json::Value, ()>>,
    pub inverse: String,
    /// Its value depends on the environment, so it is not kept. `bin_size` does
    /// not count: the store refuses to read with it.
    pub by_context: bool,
    pub depends: Vec<Vec<String>>,
    /// Computed before a new record is stored, which then has a value of it,
    /// be it an empty one.
    pub precompute: bool,
    /// Whether a copy of the record takes the value over.
    pub copied: bool,
    /// For a stored many2one, what becomes of the record when the one it leads
    /// to is deleted: `set null`, `cascade` or `restrict`.
    pub ondelete: String,
}

impl Field {
    pub fn is_relation(&self) -> bool {
        matches!(self.kind.as_str(), "many2one" | "one2many" | "many2many")
    }

    /// Whether Odoo stores this value of the field as NULL. A zero is stored as
    /// one, and so is a boolean's `False`.
    pub fn is_null(&self, value: &Value) -> bool {
        match (self.kind.as_str(), value) {
            ("integer" | "float" | "monetary" | "boolean", _) => false,
            ("many2one", Value::Records(r)) => r.ids.is_empty(),
            (_, value) => matches!(value, Value::None | Value::Bool(false)),
        }
    }

    pub fn field_type(&self) -> FieldType {
        match self.kind.as_str() {
            "many2one" | "one2many" | "many2many" => FieldType::Relation(self.comodel.clone()),
            "integer" => FieldType::Int,
            "float" | "monetary" => FieldType::Float,
            _ => FieldType::Scalar,
        }
    }
}

/// A computed field and the relations from its record to the one it depends on.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Dependent {
    pub model: String,
    pub field: String,
    pub path: Vec<String>,
}

type Id = (String, String);

/// The fields of every model, and what depends on each.
#[derive(Debug, Default)]
pub struct Registry {
    models: BTreeMap<String, BTreeMap<String, Field>>,
    dependents: BTreeMap<Id, Vec<Dependent>>,
    /// By model, the fields its records are read in order of, and whether each
    /// descends.
    orders: BTreeMap<String, Vec<(String, bool)>>,
    /// By model, the methods that check its records and the fields after whose
    /// change they do.
    checks: BTreeMap<String, Vec<(String, Vec<String>)>>,
}

fn parse_domain(text: &str) -> Option<Result<Leaves, String>> {
    if text.is_empty() {
        return None;
    }
    let read = || {
        let leaves: Vec<(String, String, serde_json::Value)> = serde_json::from_str(text).ok()?;
        leaves
            .into_iter()
            .map(|(field, op, value)| {
                let values = match (op.as_str(), value) {
                    ("=", v @ (serde_json::Value::String(_) | serde_json::Value::Bool(_))) => {
                        vec![v]
                    }
                    ("in", serde_json::Value::Array(vs))
                        if vs.iter().all(serde_json::Value::is_string) =>
                    {
                        vs
                    }
                    _ => return None,
                };
                Some((field, values))
            })
            .collect::<Option<Vec<_>>>()
    };
    Some(read().ok_or_else(|| text.to_owned()))
}

impl Registry {
    /// Parses the exported tables. The error names the line.
    pub fn parse(fields: &str, models: &str, checks: &str) -> Result<Self, String> {
        let mut lines = fields.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<&str> = lines.next().ok_or("an empty table")?.split('\t').collect();
        let mut registry = Self::default();
        for line in lines {
            let row: BTreeMap<&str, &str> = columns.iter().copied().zip(line.split('\t')).collect();
            let get = |name: &str| {
                row.get(name)
                    .copied()
                    .ok_or_else(|| format!("no {name} in: {line}"))
            };
            let split = |text: &str, by: char| -> Vec<String> {
                text.split(by)
                    .filter(|p| !p.is_empty())
                    .map(str::to_owned)
                    .collect()
            };
            let field =
                Field {
                    name: get("field")?.to_owned(),
                    kind: get("type")?.to_owned(),
                    comodel: get("comodel")?.to_owned(),
                    inverse_name: get("inverse_name")?.to_owned(),
                    domain: parse_domain(get("domain")?),
                    related: split(get("related")?, '.'),
                    compute: get("compute")?.to_owned(),
                    stored: get("store")? == "1",
                    editable: get("given")? == "1",
                    digits: match get("digits")? {
                        "" => None,
                        n => Some(n.parse().map_err(|_| format!("digits in: {line}"))?),
                    },
                    currency_field: get("currency_field")?.to_owned(),
                    company_dependent: get("company_dependent")? == "1",
                    relation: match split(get("relation")?, ':').as_slice() {
                        [] => None,
                        [table, one, other] => Some((table.clone(), one.clone(), other.clone())),
                        _ => return Err(format!("relation in: {line}")),
                    },
                    default: match get("default")? {
                        "" => None,
                        "?" => Some(Err(())),
                        text => Some(Ok(serde_json::from_str(text)
                            .map_err(|_| format!("default in: {line}"))?)),
                    },
                    inverse: get("inverse")?.to_owned(),
                    by_context: split(get("context")?, ',')
                        .iter()
                        .any(|key| key != "bin_size"),
                    depends: split(get("depends")?, ',')
                        .iter()
                        .map(|p| split(p, '.'))
                        .collect(),
                    precompute: get("precompute")? == "1",
                    copied: get("copy")? == "1",
                    ondelete: get("ondelete")?.to_owned(),
                };
            registry
                .models
                .entry(get("model")?.to_owned())
                .or_default()
                .insert(get("field")?.to_owned(), field);
        }
        registry.link();
        for line in models.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let (model, order) = line
                .split_once('\t')
                .ok_or_else(|| format!("no order in: {line}"))?;
            let parts = order.split(',').map(|part| {
                let mut words = part.split_whitespace();
                let field = words.next().unwrap_or_default().to_owned();
                (
                    field,
                    words.next().is_some_and(|w| w.eq_ignore_ascii_case("desc")),
                )
            });
            registry.orders.insert(model.to_owned(), parts.collect());
        }
        for line in checks.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let [model, method, fields] = line.split('\t').collect::<Vec<_>>()[..] else {
                return Err(format!("no constraint: {line}"));
            };
            let fields = fields.split(',').map(str::to_owned).collect();
            let of_model = registry.checks.entry(model.to_owned()).or_default();
            of_model.push((method.to_owned(), fields));
        }
        Ok(registry)
    }

    /// Turn each dependency path into an entry per step: a field depends on
    /// the last field of the path and on every relation along it.
    fn link(&mut self) {
        let mut dependents: BTreeMap<Id, Vec<Dependent>> = BTreeMap::new();
        for (model, fields) in &self.models {
            for (name, field) in fields {
                for path in &field.depends {
                    let mut at = model.as_str();
                    for (step, part) in path.iter().enumerate() {
                        let entry = Dependent {
                            model: model.clone(),
                            field: name.clone(),
                            path: path[..step].to_vec(),
                        };
                        dependents
                            .entry((at.to_owned(), part.clone()))
                            .or_default()
                            .push(entry);
                        // A model outside the table never changes here.
                        match self.field(at, part) {
                            Some(f) if f.is_relation() => at = &f.comodel,
                            _ => break,
                        }
                    }
                }
            }
        }
        for list in dependents.values_mut() {
            list.sort();
            list.dedup();
        }
        self.dependents = dependents;
    }

    pub fn field(&self, model: &str, name: &str) -> Option<&Field> {
        self.models.get(model)?.get(name)
    }

    pub fn fields(&self, model: &str) -> impl Iterator<Item = (&str, &Field)> {
        self.models
            .get(model)
            .into_iter()
            .flatten()
            .map(|(n, f)| (n.as_str(), f))
    }

    pub fn order(&self, model: &str) -> Option<&[(String, bool)]> {
        self.orders.get(model).map(Vec::as_slice)
    }

    /// The methods that check a record after a change of these fields.
    pub(crate) fn checks<'a>(
        &'a self,
        model: &str,
        names: &'a [&str],
    ) -> impl Iterator<Item = &'a str> {
        let of_model = self.checks.get(model).into_iter().flatten();
        of_model
            .filter(|(_, fields)| fields.iter().any(|f| names.contains(&f.as_str())))
            .map(|(method, _)| method.as_str())
    }

    /// The fields one method computes.
    pub(crate) fn computed_by<'a>(
        &'a self,
        model: &str,
        compute: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a Field)> {
        self.models
            .get(model)
            .into_iter()
            .flatten()
            .filter(move |(_, f)| f.compute == compute)
            .map(|(n, f)| (n.as_str(), f))
    }

    pub(crate) fn dependents(&self, model: &str, field: &str) -> &[Dependent] {
        self.dependents
            .get(&(model.to_owned(), field.to_owned()))
            .map_or(&[], Vec::as_slice)
    }

    /// The one2many fields of any model that `field` of `model` leads back to.
    pub(crate) fn backwards<'a>(
        &'a self,
        model: &'a str,
        field: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a str)> {
        self.models.iter().flat_map(move |(owner, fields)| {
            fields
                .iter()
                .filter(move |(_, f)| {
                    f.kind == "one2many" && f.comodel == model && f.inverse_name == field
                })
                .map(move |(name, _)| (owner.as_str(), name.as_str()))
        })
    }
}
