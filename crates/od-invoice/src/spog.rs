//! What Odoo declares of its fields and methods, as a graph in lance-graph's cube.
//!
//! A quad has its G first: the class, which is the left half of a classid. Each model
//! with a class has a tile of 256 positions, and a field is at the place where its model
//! declares it. The methods are after those, in the order of their addresses
//! `class :: F###` ([`crate::behaviour`]). So a position stands for an address, and
//! nothing here is found by its name once a question is put. An arm never comes out
//! without its class: alone it would be one of `0xFFFF`.
//!
//! | relation | from | to |
//! |---|---|---|
//! | [`DUE`] | a field | one that `@api.depends` computes from it, also over a list that it leads back to |
//! | [`COMPUTED`] | a field | the method that computes it |
//! | [`CHECKED`] | a field | a method that `@api.constrains` runs after it |
//!
//! ON is the class and its records, WHEN is a change of these fields, DO is the
//! addresses that come out. PostgreSQL has none of this: it is read from the harvest of Odoo's
//! registry by [`Spog::new`].
//!
//! What `scripts/oracle/export_registry.py` found in the trigger trees of a running Odoo
//! is what the cube answers (`tests/spog.rs`).

use std::collections::{BTreeSet, HashMap};

use lance_graph_dt64::dr::MapTable;
use lance_graph_xlog::cube::{Cube, ReachDir, SetExpr, SetId};
use ogar_vocab::ports::{OdooPort, PortSpec};

use crate::behaviour;

/// Positions of a tile, which is a model with a class.
const TILE: u32 = 256;

const DUE: u32 = 0;
const COMPUTED: u32 = 1;
const CHECKED: u32 = 2;

/// The graph of the registry.
pub struct Spog {
    table: MapTable,
    cube: Cube,
    /// By tile, the model and its fields by their place.
    graphs: Vec<(String, Vec<String>)>,
    tiles: HashMap<String, u32>,
    /// The addresses of the methods, by their place after the fields.
    does: Vec<u32>,
    /// The changes that were asked about, by their positions. The cube keeps each set
    /// that it was given.
    asked: HashMap<Vec<u32>, SetId>,
    /// The models that have fields and no class. What leads to them is not here.
    pub without_class: Vec<String>,
}

/// What follows from a change.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct After {
    /// The fields that are computed again, by model and name, in the order of their
    /// addresses, with those that changed.
    pub due: Vec<(String, String)>,
    /// The addresses of the methods that compute them.
    pub computes: Vec<u32>,
    /// The addresses of the methods that check the records.
    pub checks: Vec<u32>,
}

impl Spog {
    /// # Errors
    ///
    /// Where the harvest cannot be read, a model has more fields than a tile has
    /// positions, or the cube refuses it.
    pub fn new() -> Result<Self, String> {
        let registry = crate::registry()?;
        let (mut graphs, mut without_class) = (Vec::new(), Vec::new());
        for model in registry.models() {
            if OdooPort::class_id(model).is_none() {
                without_class.push(model.to_owned());
                continue;
            }
            let mut fields: Vec<_> = registry.fields(model).collect();
            fields.sort_by_key(|(_, field)| field.place);
            if fields.len() > TILE as usize {
                return Err(format!("{model} has {} fields", fields.len()));
            }
            let names = fields.into_iter().map(|(name, _)| name.to_owned());
            graphs.push((model.to_owned(), names.collect::<Vec<_>>()));
        }
        let tiles = graphs.iter().zip(0..);
        let tiles: HashMap<String, u32> = tiles.map(|((m, _), at)| (m.clone(), at)).collect();
        let at = |model: &str, name: &str| {
            let field = registry.field(model, name)?;
            Some(tiles.get(model)? * TILE + field.place as u32)
        };

        let due = registry.changes();
        let due = due.filter_map(|((m, f), (n, g))| Some((at(&m, &f)?, at(n, g)?)));
        let mut due: Vec<(u32, u32)> = due.collect();
        let mut computed = Vec::new();
        for (model, names) in &graphs {
            for name in names {
                let method = registry.field(model, name).map(|field| field.method());
                let by = method.and_then(|method| behaviour::address(model, method));
                computed.extend(at(model, name).zip(by));
            }
        }
        let mut checked = Vec::new();
        for (model, method, fields) in registry.checked() {
            let by = behaviour::address(model, method);
            let fields = fields.iter().filter_map(|field| at(model, field));
            checked.extend(fields.filter_map(|field| Some((field, by?))));
        }
        let does: BTreeSet<u32> = computed.iter().chain(&checked).map(|edge| edge.1).collect();
        let does: Vec<u32> = does.into_iter().collect();
        let first = tiles.len() as u32 * TILE;
        for (_, by) in computed.iter_mut().chain(&mut checked) {
            *by = first + does.partition_point(|address| address < by) as u32;
        }
        for relation in [&mut due, &mut computed, &mut checked] {
            relation.sort_unstable();
            relation.dedup();
        }

        let refused = |e: &dyn std::fmt::Debug| format!("the cube refuses the registry: {e:?}");
        let all = first + (does.len() as u32).next_multiple_of(TILE);
        let mut table = MapTable::standing(1, 1, all.div_ceil(1 << 16)).map_err(|e| refused(&e))?;
        table.extend_to(1, 1, all).map_err(|e| refused(&e))?;
        let frame = table.seal();
        let of: Vec<u32> = (0..all / TILE).collect();
        let cube = Cube::new_tiled(&table, &frame, &of, &[&due, &computed, &checked]);
        Ok(Self {
            cube: cube.map_err(|e| refused(&e))?,
            table,
            graphs,
            tiles,
            does,
            asked: HashMap::new(),
            without_class,
        })
    }

    fn at(&self, model: &str, name: &str) -> Option<u32> {
        let tile = *self.tiles.get(model)?;
        let names = &self.graphs[tile as usize].1;
        let place = names.iter().position(|known| known == name)?;
        Some(tile * TILE + place as u32)
    }

    /// What a change of these fields of a model makes due, through any number of
    /// fields, and what is done then.
    ///
    /// # Errors
    ///
    /// Where the model has no such field here.
    pub fn after(&mut self, model: &str, names: &[&str]) -> Result<After, String> {
        let at = |name: &&str| {
            let at = self.at(model, name);
            at.ok_or_else(|| format!("{model}.{name} is not in the graph"))
        };
        let changed: BTreeSet<u32> = names.iter().map(at).collect::<Result<_, _>>()?;
        let changed: Vec<u32> = changed.into_iter().collect();
        let refused = |e| format!("the cube refuses the question: {e:?}");
        let known = match self.asked.get(&changed) {
            Some(known) => *known,
            None => {
                let new = self.cube.add_set(&self.table, &changed).map_err(refused)?;
                *self.asked.entry(changed).or_insert(new)
            }
        };
        let changed = SetExpr::Set(known);
        let step = |by, from: &SetExpr| {
            SetExpr::reach_dir(by, ReachDir::Forward, from.clone(), SetExpr::column(by, 1))
        };
        let due = step(DUE, &changed);
        let (computed, checked) = (step(COMPUTED, &due), step(CHECKED, &changed));
        let ask = |what: &SetExpr| self.cube.set_mask(&self.table, what).map_err(refused);
        let first = self.graphs.len() as u32 * TILE;
        let does = |mask: Vec<u64>| -> Vec<u32> {
            // The fields that led there are among the answer.
            let places = positions(&mask).filter_map(|at| at.checked_sub(first));
            places.map(|place| self.does[place as usize]).collect()
        };
        let name = |at: u32| {
            let (model, names) = &self.graphs[(at / TILE) as usize];
            (model.clone(), names[(at % TILE) as usize].clone())
        };
        Ok(After {
            due: positions(&ask(&due)?).map(name).collect(),
            computes: does(ask(&computed)?),
            checks: does(ask(&checked)?),
        })
    }
}

/// The set bits of a mask, for whoever reads the answer.
fn positions(mask: &[u64]) -> impl Iterator<Item = u32> + '_ {
    let words = mask.iter().zip(0u32..);
    words.flat_map(|(word, at)| {
        let bits = (0..64).filter(move |bit| word >> bit & 1 == 1);
        bits.map(move |bit| at * 64 + bit)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_that_was_asked_adds_no_set() {
        let mut graph = Spog::new().unwrap();
        let first = graph.after("account.move", &["date", "partner_id"]);
        assert!(!first.as_ref().unwrap().due.is_empty());
        let again = graph.after("account.move", &["partner_id", "date", "date"]);
        assert_eq!((again, graph.asked.len()), (first.clone(), 1));
        let other = graph.after("account.move", &["ref"]);
        assert_ne!(other, first);
        assert_eq!(graph.asked.len(), 2);
    }
}
