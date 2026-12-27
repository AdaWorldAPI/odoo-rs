//! When a field is computed: `ON :: DO`, called by a change.
//!
//! Each method that computes fields is registered in a DT64 `BindStore` at its
//! address (see [`behaviour`]). ON is the population it works on: the records of
//! the class on the left of the address, which can be narrowed further. It is
//! never what sets the method off. That is WHEN: a change of the fields
//! of the record that the method depends on, as `@api.depends` names them; a
//! relation stands for all that is read through it. The basis of a model are
//! its fields as they are declared, a position for each.
//!
//! A `MethodBinding` has a guard over values for its WHEN and no word for a
//! change, so the masks of the changes are kept here, by address, and its field
//! `on` stays empty.
//!
//! So what a change makes due on the same record is found in masks. What it
//! makes due on other records is reached through a relation, and that is not
//! here: `od_orm::Triggers` has it from Odoo's registry.

use std::collections::BTreeMap;

use lance_graph_contract::class_view::{ClassId, ClassView, WideFieldMask};
use lance_graph_contract::ontology::{DisplayTemplate, FieldRef};
use lance_graph_contract::set_rules::{Population, Truth};
use lance_graph_dt64::dr::Extent;
use lance_graph_dt64::{
    BindStore, ClassSchema, MethodBinding, MethodId, SchemaRev, SigRev, ValueDemand,
};
use od_orm::Registry;

use crate::behaviour;

const REV: SchemaRev = SchemaRev(1);

/// The fields of the models, by the addresses of what is done on them.
#[derive(Default)]
struct Bases {
    models: BTreeMap<String, Vec<FieldRef>>,
    /// The model whose fields the masks of an address are of.
    of: BTreeMap<u32, String>,
}

impl ClassView for Bases {
    /// A class can be of two models. What is done has the basis of its own.
    fn fields(&self, _: ClassId) -> &[FieldRef] {
        &[]
    }

    fn template(&self, _: ClassId) -> DisplayTemplate {
        DisplayTemplate::Detail
    }

    fn dolce_category_id(&self, _: ClassId) -> u8 {
        0
    }

    fn lens_fields(&self, lens: u32) -> Option<&[FieldRef]> {
        Some(self.models.get(self.of.get(&lens)?)?)
    }
}

/// What stands without an address.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unplaced {
    /// A related field follows another. No method of its model computes it.
    Related(String, String),
    /// The method is not compiled, and with it goes when it would be called.
    NotCompiled(String, String),
}

/// What each model computes, and when.
pub struct When {
    store: BindStore,
    bases: Bases,
    /// By address, WHEN it is called: after a change of one of these fields.
    after: BTreeMap<u32, WideFieldMask>,
    /// By model and method, the fields that it computes, each after a change of
    /// which others: a method with arguments computes others with each of them.
    computes: BTreeMap<(String, String), Vec<(WideFieldMask, WideFieldMask)>>,
    /// By model: related fields, and those that they follow.
    follow: BTreeMap<String, Vec<(WideFieldMask, WideFieldMask)>>,
    unplaced: Vec<Unplaced>,
}

impl When {
    /// Registers what `registry` says of the models that have a class.
    pub fn new(registry: &Registry) -> Result<Self, String> {
        let mut when = Self {
            store: BindStore::new(),
            bases: Bases::default(),
            after: BTreeMap::new(),
            computes: BTreeMap::new(),
            follow: BTreeMap::new(),
            unplaced: Vec::new(),
        };
        for model in behaviour::models() {
            when.place(registry, model)?;
        }
        Ok(when)
    }

    fn place(&mut self, registry: &Registry, model: &str) -> Result<(), String> {
        let mut fields: Vec<_> = registry.fields(model).map(|(_, field)| field).collect();
        fields.sort_by_key(|field| field.place);
        if fields.is_empty() {
            return Ok(());
        }
        let position = |name: &str| fields.iter().position(|f| f.name == name);
        let mask = |names: &mut dyn Iterator<Item = &str>| -> Result<WideFieldMask, String> {
            let at = |name: &str| {
                let at = position(name).and_then(|p| u8::try_from(p).ok());
                at.ok_or_else(|| format!("{model}.{name} has no position"))
            };
            let positions = names.map(at).collect::<Result<Vec<u8>, _>>()?;
            Ok(WideFieldMask::from_positions(&positions))
        };
        let basis = fields.iter().map(|f| {
            let iri = format!("odoo:{model}/{}", f.name);
            FieldRef::new(iri, f.name.clone())
        });
        self.bases.models.insert(model.to_owned(), basis.collect());

        // By method, and by what it is called with.
        type Rules<'a> = BTreeMap<&'a str, (WideFieldMask, WideFieldMask)>;
        let mut methods: BTreeMap<&str, Rules<'_>> = BTreeMap::new();
        for field in &fields {
            if field.compute.is_empty() && field.related.is_empty() {
                continue;
            }
            let read = field.depends.iter().filter_map(|path| path.first());
            let after = mask(&mut read.map(String::as_str))?;
            let own = mask(&mut std::iter::once(&*field.name))?;
            if !field.related.is_empty() {
                let of = (model.to_owned(), field.name.clone());
                self.unplaced.push(Unplaced::Related(of.0.clone(), of.1));
                self.follow.entry(of.0).or_default().push((after, own));
                continue;
            }
            let none = || {
                (
                    WideFieldMask::from_positions(&[]),
                    WideFieldMask::from_positions(&[]),
                )
            };
            let rules = methods.entry(field.method()).or_default();
            let known = rules.entry(&field.compute).or_insert_with(none);
            known.0.union_with(&after);
            known.1.union_with(&own);
        }
        let schema = ClassSchema {
            schema_rev: REV,
            field_count: fields.len(),
            extent: Extent::DR256_SQ_X64,
        };
        for (name, rules) in methods {
            let rules: Vec<_> = rules.into_values().collect();
            let mut after = WideFieldMask::from_positions(&[]);
            rules.iter().for_each(|(by, _)| after.union_with(by));
            let of = (model.to_owned(), name.to_owned());
            let Some(address) = behaviour::address(model, name) else {
                self.unplaced.push(Unplaced::NotCompiled(of.0, of.1));
                continue;
            };
            if let Some(other) = self.bases.of.insert(address, model.to_owned()) {
                return Err(format!("{address:#010X} is of {other} and of {model}"));
            }
            let method = MethodBinding {
                id: MethodId(address & 0xFFFF),
                sig_rev: SigRev(1),
                name: name.to_owned(),
                reads: after.clone(),
                on: WideFieldMask::from_positions(&[]),
                when: None,
                // What it writes, it writes itself: it has no word for that.
                effects: Vec::new(),
                population: Population::Distinct,
                truth: Truth::TwoValued,
                demand: ValueDemand::Values,
            };
            let registered = self
                .store
                .register(&self.bases, address, schema, vec![method]);
            registered.map_err(|e| format!("{model}.{name}: {e:?}"))?;
            self.after.insert(address, after);
            self.computes.insert(of, rules);
        }
        Ok(())
    }

    /// The addresses of what a change of these fields of a record of `model`
    /// calls on it, in their order.
    pub fn called(&self, model: &str, changed: &WideFieldMask) -> Result<Vec<u32>, String> {
        let mut called = Vec::new();
        for (&address, of) in &self.bases.of {
            if of != model {
                continue;
            }
            if self.after[&address].intersect(changed).is_empty() {
                continue;
            }
            let there = self.store.resolve(&self.bases, address, REV);
            there.map_err(|e| format!("{address:#010X}: {e:?}"))?;
            called.push(address);
        }
        Ok(called)
    }

    /// The fields that a change of these makes due on the same record, one from
    /// the other until there are no more.
    pub fn due(&self, model: &str, changed: &WideFieldMask) -> Result<WideFieldMask, String> {
        let mut due = WideFieldMask::from_positions(&[]);
        let mut by = changed.clone();
        loop {
            let mut next = due.clone();
            for address in self.called(model, &by)? {
                let method = behaviour::method(address).ok_or("a method stands there")?;
                let of = (model.to_owned(), method.name.to_owned());
                for (after, own) in &self.computes[&of] {
                    if !after.intersect(&by).is_empty() {
                        next.union_with(own);
                    }
                }
            }
            for (after, own) in self.follow.get(model).into_iter().flatten() {
                if !after.intersect(&by).is_empty() {
                    next.union_with(own);
                }
            }
            if next == due {
                return Ok(due);
            }
            by = changed.union(&next);
            due = next;
        }
    }

    /// The fields of `model`, each at its position.
    pub fn fields(&self, model: &str) -> impl Iterator<Item = &str> {
        let fields = self.bases.models.get(model).into_iter().flatten();
        fields.map(|field| field.label.as_str())
    }

    #[must_use]
    pub fn unplaced(&self) -> &[Unplaced] {
        &self.unplaced
    }

    /// What is registered at `address`.
    pub fn binding(&self, address: u32) -> Result<&MethodBinding, String> {
        let there = self.store.resolve(&self.bases, address, REV);
        let there = there.map_err(|e| format!("{address:#010X}: {e:?}"))?;
        there
            .methods
            .first()
            .ok_or_else(|| format!("{address:#010X} is empty"))
    }

    /// The addresses under which something is registered.
    pub fn addresses(&self) -> impl Iterator<Item = u32> + '_ {
        self.bases.of.keys().copied()
    }
}
