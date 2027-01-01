//! What Odoo's registry declares of each field, read from the table that
//! `scripts/oracle/export_registry.py` writes.

use std::collections::BTreeMap;

use ruff_python_polyfill::{FieldType, Value};

use crate::names::Named;

/// What a one2many's lines must have: a field, some values, and whether it has
/// one of them or none.
pub type Leaves = Vec<(String, Vec<serde_json::Value>, bool)>;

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
    /// The method that computes it. One that is given texts besides the records
    /// has them in brackets: `method(a,b)`.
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
    pub default: Option<Result<serde_json::Value, String>>,
    pub inverse: String,
    /// Its value depends on the environment, so it is not kept. `bin_size` does
    /// not count: the store refuses to read with it.
    pub by_context: bool,
    pub depends: Vec<Vec<String>>,
    /// Computed before a new record is stored, which then has a value of it,
    /// be it an empty one.
    pub precompute: bool,
    /// Which of the fields of its model it is, as they are declared. What is
    /// due is computed in this order.
    pub place: usize,
    /// Whether a copy of the record takes the value over.
    pub copied: bool,
    /// For a stored many2one, what becomes of the record when the one it leads
    /// to is deleted: `set null`, `cascade` or `restrict`.
    pub ondelete: String,
    /// Not to be changed by a user.
    pub readonly: bool,
    /// The method that turns a condition on a field without a column into one
    /// on others.
    pub search: String,
    /// The class of the field, by its qualified name.
    pub class: String,
    /// What it has besides, where that is not what its class has. Under `?` are
    /// the names of what the table cannot hold.
    pub own: serde_json::Map<String, serde_json::Value>,
}

impl Field {
    /// Whether it is a text that each language has its own of.
    pub(crate) fn is_translated(&self) -> bool {
        self.lacks("translate") || self.says("translate")
    }

    /// Whether the table has no word for this attribute: a function, mostly.
    pub(crate) fn lacks(&self, name: &str) -> bool {
        let others = self.own.get("?").and_then(|others| others.as_array());
        others.is_some_and(|others| others.iter().any(|o| o == name))
    }

    fn says(&self, name: &str) -> bool {
        self.own.get(name).is_some_and(|by| by == true)
    }

    /// Whether the field is one of the record that this one adds to, which its
    /// model names in `_inherits`.
    pub(crate) fn is_inherited(&self) -> bool {
        self.says("inherited")
    }

    /// Whether the many2one leads to that record.
    pub(crate) fn is_delegate(&self) -> bool {
        self.says("delegate")
    }

    /// Whether a value that is written goes on to the field it is related to.
    pub(crate) fn writes_on(&self) -> bool {
        !self.related.is_empty() && !self.readonly
    }

    /// The name of the method that computes it.
    pub fn method(&self) -> &str {
        self.compute.split('(').next().unwrap_or_default()
    }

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
#[derive(Debug, Default, Clone)]
pub struct Registry {
    models: Named<Named<Field>>,
    /// By model and field.
    dependents: Named<Named<Vec<Dependent>>>,
    /// By model, the fields its records are read in order of, and whether each
    /// descends.
    orders: Named<Vec<(String, bool)>>,
    /// What Odoo sets of a model when it loads it, `_order` and others.
    attributes: Named<Named<String>>,
    /// By model, the methods that check its records and the fields after whose
    /// change they do.
    checks: BTreeMap<String, Vec<(String, Vec<String>)>>,
    /// By model: the methods `@api.ondelete` runs before a deletion.
    deletions: BTreeMap<String, Vec<String>>,
    /// By the model and the many2one that they lead back over: the one2many fields.
    lists: Named<Named<Vec<Id>>>,
    /// The fields with a column that need a value, by model.
    required: Vec<Id>,
}

/// What a model is ordered by, as Odoo writes it, and whether each descends.
pub(crate) fn ordered_by(order: &str) -> Vec<(String, bool)> {
    let one = |part: &str| {
        let mut words = part.split_whitespace();
        let field = words.next().unwrap_or_default().to_owned();
        let descends = words.next().is_some_and(|w| w.eq_ignore_ascii_case("desc"));
        (field, descends)
    };
    order.split(',').map(one).collect()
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
                    ("in" | "not in", serde_json::Value::Array(vs))
                        if vs.iter().all(serde_json::Value::is_string) =>
                    {
                        vs
                    }
                    _ => return None,
                };
                Some((field, values, op != "not in"))
            })
            .collect::<Option<Vec<_>>>()
    };
    Some(read().ok_or_else(|| text.to_owned()))
}

impl Registry {
    /// Parses the exported tables. The error names the line.
    pub fn parse(
        fields: &str,
        models: &str,
        checks: &str,
        deletions: &str,
    ) -> Result<Self, String> {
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
                        by if by.starts_with('?') => Some(Err(by[1..].to_owned())),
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
                    place: 0,
                    copied: get("copy")? == "1",
                    ondelete: get("ondelete")?.to_owned(),
                    readonly: get("readonly")? == "1",
                    search: get("search")?.to_owned(),
                    class: match get("class")? {
                        "" => String::new(),
                        class => format!("odoo.orm.{class}"),
                    },
                    own: match get("own")? {
                        "" => serde_json::Map::new(),
                        own => serde_json::from_str(own).map_err(|e| format!("{e} in: {line}"))?,
                    },
                };
            let fields = registry
                .models
                .or_insert_with(get("model")?, Named::default);
            let place = fields.len();
            fields.insert(get("field")?, Field { place, ..field });
        }
        let mut lines = models.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
        for line in lines {
            let cells: Vec<&str> = line.split('\t').collect();
            let [model, order, ..] = cells[..] else {
                return Err(format!("no order in: {line}"));
            };
            let attributes = columns.iter().zip(&cells).skip(1);
            let own = registry.attributes.or_insert_with(model, Named::default);
            // A method says it, and this is what it says without a context.
            let asked = order.strip_prefix('?');
            for (name, cell) in attributes {
                if asked.is_none() || *name != "order" {
                    own.insert(&format!("_{name}"), (*cell).to_owned());
                }
            }
            registry
                .orders
                .insert(model, ordered_by(asked.unwrap_or(order)));
        }
        for line in checks.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let [model, method, fields] = line.split('\t').collect::<Vec<_>>()[..] else {
                return Err(format!("no constraint: {line}"));
            };
            let fields = fields.split(',').map(str::to_owned).collect();
            let of_model = registry.checks.entry(model.to_owned()).or_default();
            of_model.push((method.to_owned(), fields));
        }
        for line in deletions.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let (model, method) = line
                .split_once('\t')
                .ok_or_else(|| format!("no check of a deletion: {line}"))?;
            let of_model = registry.deletions.entry(model.to_owned()).or_default();
            of_model.push(method.to_owned());
        }
        registry.link();
        Ok(registry)
    }

    /// Take over fields that only one database has, each with its model. One of
    /// a model that is not here is left out.
    pub fn extend(&mut self, fields: Vec<(String, Field)>) {
        for (model, field) in fields {
            if let Some(known) = self.models.get_mut(&model) {
                known.insert(&field.name.clone(), field);
            }
        }
        self.link();
    }

    /// Turn each dependency path into an entry per step: a field depends on
    /// the last field of the path and on every relation along it.
    fn link(&mut self) {
        self.lists = Named::default();
        self.required.clear();
        for (model, fields) in self.models.iter() {
            for (name, field) in fields.iter() {
                let place = || (model.to_owned(), name.to_owned());
                if field.kind == "one2many" {
                    let of = self.lists.or_insert_with(&field.comodel, Named::default);
                    let of = of.or_insert_with(&field.inverse_name, Vec::new);
                    of.push(place());
                } else if field.kind != "many2many"
                    && field.stored
                    && field.own.get("required") == Some(&true.into())
                {
                    self.required.push(place());
                }
            }
        }
        let mut dependents: Named<Named<Vec<Dependent>>> = Named::default();
        for (model, fields) in self.models.iter() {
            for (name, field) in fields.iter() {
                // The domain of a many2many names fields too, but nothing
                // computes it again when they change.
                if field.compute.is_empty() && field.related.is_empty() {
                    continue;
                }
                for path in &field.depends {
                    let mut at = model;
                    for (step, part) in path.iter().enumerate() {
                        // No change of a record that stays reaches a wizard.
                        if self.is_transient(model) && !self.is_transient(at) {
                            break;
                        }
                        let entry = Dependent {
                            model: model.to_owned(),
                            field: name.to_owned(),
                            path: path[..step].to_vec(),
                        };
                        dependents
                            .or_insert_with(at, Named::default)
                            .or_insert_with(part, Vec::new)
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
        dependents.each(|_, of| {
            of.each(|_, list| {
                list.sort();
                list.dedup();
            });
        });
        self.dependents = dependents;
    }

    pub fn field(&self, model: &str, name: &str) -> Option<&Field> {
        self.models.get(model)?.get(name)
    }

    pub fn fields(&self, model: &str) -> impl Iterator<Item = (&str, &Field)> {
        self.models.get(model).into_iter().flat_map(Named::iter)
    }

    /// The many2ones to the records that one of `model` adds to.
    pub(crate) fn delegates(&self, model: &str) -> Vec<&Field> {
        let fields = self.fields(model).map(|(_, field)| field);
        fields.filter(|field| field.is_delegate()).collect()
    }

    /// The fields that `model` has by the many2one `delegate`.
    pub(crate) fn inherited<'a>(
        &'a self,
        model: &str,
        delegate: &'a str,
    ) -> impl Iterator<Item = &'a Field> {
        let fields = self.fields(model).map(|(_, field)| field);
        fields.filter(move |field| {
            field.is_inherited() && field.related.first().is_some_and(|by| by == delegate)
        })
    }

    /// What a model is ordered by where no context says otherwise.
    pub fn order(&self, model: &str) -> Option<&[(String, bool)]> {
        self.orders.get(model).map(Vec::as_slice)
    }

    /// An attribute of a model, empty for `None`.
    /// Whether the class of `model` is or derives from that of `of`, `None`
    /// for a model that the registry has not.
    pub(crate) fn derives(&self, model: &str, of: &str) -> Option<bool> {
        let from = self.attribute(model, "_derives")?;
        Some(model == of || from.split(' ').any(|name| name == of))
    }

    /// Whether some model has this name, or derives from one that has.
    pub(crate) fn names_a_class(&self, name: &str) -> bool {
        let derived = |from: &Named<String>| {
            let from = from.get("_derives");
            from.is_some_and(|from| from.split(' ').any(|other| other == name))
        };
        self.attributes.get(name).is_some() || self.attributes.iter().any(|(_, from)| derived(from))
    }

    pub(crate) fn attribute(&self, model: &str, name: &str) -> Option<&str> {
        self.attributes.get(model)?.get(name).map(String::as_str)
    }

    /// The table that keeps the records of a model, which has its name unless
    /// the model says another.
    pub(crate) fn table(&self, model: &str) -> String {
        match self.attribute(model, "_table") {
            None | Some("") => model.replace('.', "_"),
            Some(table) => table.to_owned(),
        }
    }

    fn is_transient(&self, model: &str) -> bool {
        self.attribute(model, "_transient") == Some("1")
    }

    /// What runs before records of a model are deleted.
    pub(crate) fn deletions(&self, model: &str) -> &[String] {
        self.deletions.get(model).map_or(&[], Vec::as_slice)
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

    pub fn models(&self) -> impl Iterator<Item = &str> {
        self.models.iter().map(|(model, _)| model)
    }

    /// The fields one method computes.
    pub(crate) fn computed_by<'a>(
        &'a self,
        model: &str,
        compute: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a Field)> {
        self.fields(model)
            .filter(move |(_, f)| f.compute == compute)
    }

    /// Each field with one that is computed from it, as the paths of `@api.depends` say.
    /// Several paths can lead from one to the other.
    pub fn changes(&self) -> impl Iterator<Item = (Id, (&str, &str))> {
        let direct = self.all_dependents();
        let direct = direct.flat_map(|(model, name, list)| {
            let of = move || (model.to_owned(), name.to_owned());
            list.iter().map(move |on| (of(), on))
        });
        // A line that comes to a record or leaves it changes the list there.
        let by_lists = self.lists.iter().flat_map(move |(model, of)| {
            of.iter().flat_map(move |(back, lists)| {
                let on = lists.iter().flat_map(|(m, name)| self.dependents(m, name));
                on.map(move |on| ((model.to_owned(), back.to_owned()), on))
            })
        });
        let all = direct.chain(by_lists);
        all.map(|(of, on)| (of, (on.model.as_str(), on.field.as_str())))
    }

    /// The methods that check the records of a model, each with the fields after whose
    /// change it does.
    pub fn checked(&self) -> impl Iterator<Item = (&str, &str, &[String])> {
        self.checks.iter().flat_map(|(model, list)| {
            let list = list.iter();
            list.map(move |(method, fields)| (model.as_str(), method.as_str(), &fields[..]))
        })
    }

    pub(crate) fn all_dependents(&self) -> impl Iterator<Item = (&str, &str, &[Dependent])> {
        self.dependents.iter().flat_map(|(model, of)| {
            of.iter()
                .map(move |(name, list)| (model, name, list.as_slice()))
        })
    }

    pub(crate) fn dependents(&self, model: &str, field: &str) -> &[Dependent] {
        let of = self.dependents.get(model).and_then(|of| of.get(field));
        of.map_or(&[], Vec::as_slice)
    }

    /// The many2many fields of the other model that read the table of `field`
    /// of `model` from its other side.
    pub(crate) fn mirrors<'a>(&'a self, model: &'a str, field: &Field) -> Vec<&'a str> {
        let Some((table, one, other)) = &field.relation else {
            return Vec::new();
        };
        self.fields(&field.comodel)
            .filter(|(_, f)| f.kind == "many2many" && f.stored && f.comodel == model)
            .filter(|(_, f)| {
                f.relation
                    .as_ref()
                    .is_some_and(|(t, a, b)| t == table && a == other && b == one)
            })
            .map(|(name, _)| name)
            .collect()
    }

    /// The one2many fields of any model that `field` of `model` leads back to.
    pub(crate) fn backwards<'a>(
        &'a self,
        model: &'a str,
        field: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a str)> {
        let lists = self.lists.get(model).and_then(|of| of.get(field));
        let lists = lists.into_iter().flatten();
        lists.map(|(owner, name)| (owner.as_str(), name.as_str()))
    }

    /// The fields with a column that need a value, by model.
    pub(crate) fn required(&self) -> impl Iterator<Item = (&str, &str)> {
        let all = self.required.iter();
        all.map(|(model, name)| (model.as_str(), name.as_str()))
    }
}
