//! The table of a many2many as a relation of lance-graph's cube.
//!
//! The records of both sides have positions there, those of the first column before those
//! of the second, each side in tiles of its own and in the order of its ids. What a record
//! leads to is one step along the relation, forward or back, and that is a mask.

use std::cell::RefCell;
use std::collections::BTreeMap;

use lance_graph_dt64::dr::MapTable;
use lance_graph_xlog::cube::{Cube, ReachDir, SetExpr, SetId};
use postgres::Transaction;

use crate::{ident, rows, Error};

/// Positions of a tile.
const TILE: usize = 256;

pub(crate) struct Joined {
    /// The columns of the table, and the ids that each has, ascending.
    sides: [(String, Vec<i64>); 2],
    /// The first position of the second side.
    second: usize,
    /// How many rows the table has.
    rows: usize,
    /// None where there are no pairs.
    graph: Option<Graph>,
}

struct Graph {
    table: MapTable,
    cube: RefCell<Cube>,
    /// The records that were asked about, by their positions. The cube keeps each set that
    /// it was given.
    asked: RefCell<BTreeMap<u32, SetId>>,
}

impl Joined {
    pub(crate) fn read(
        tx: &mut Transaction<'_>,
        table: &str,
        columns: &[String; 2],
    ) -> Result<Self, Error> {
        let [one, other] = columns;
        let sql = format!(
            "SELECT {one}, {other} FROM {}",
            ident(table),
            one = ident(one),
            other = ident(other),
        );
        let pair = |row: Vec<Option<String>>| {
            let mut row = row.into_iter().map(|id| id?.parse().ok());
            Some((row.next()??, row.next()??))
        };
        let read = rows(tx, &sql)?;
        let rows = read.len();
        let mut pairs: Vec<(i64, i64)> = read.into_iter().filter_map(pair).collect();
        pairs.sort_unstable();
        pairs.dedup();
        let of = Self::of_pairs(columns, &pairs);
        let of = of.map_err(|why| Error::Cube(table.to_owned(), why))?;
        Ok(Self { rows, ..of })
    }

    pub(crate) fn rows(&self) -> usize {
        self.rows
    }

    fn of_pairs(columns: &[String; 2], pairs: &[(i64, i64)]) -> Result<Self, String> {
        let ids = |of: fn(&(i64, i64)) -> i64| {
            let mut ids: Vec<i64> = pairs.iter().map(of).collect();
            ids.sort_unstable();
            ids.dedup();
            ids
        };
        let (first, last) = (ids(|pair| pair.0), ids(|pair| pair.1));
        let second = first.len().next_multiple_of(TILE);
        let all = second + last.len().next_multiple_of(TILE);
        let refused = |e: &dyn std::fmt::Debug| format!("the cube refuses it: {e:?}");
        let position = |ids: &[i64], id: i64| ids.binary_search(&id).ok();
        let at = |(a, b): &(i64, i64)| {
            let (a, b) = (position(&first, *a)?, position(&last, *b)? + second);
            Some((u32::try_from(a).ok()?, u32::try_from(b).ok()?))
        };
        let edges: Option<Vec<(u32, u32)>> = pairs.iter().map(at).collect();
        let edges = edges.ok_or("it has too many records")?;
        let graph = if pairs.is_empty() {
            None
        } else {
            let stop = u32::try_from(all).map_err(|e| refused(&e))?;
            let mut table =
                MapTable::standing(1, 1, stop.div_ceil(1 << 16)).map_err(|e| refused(&e))?;
            table.extend_to(1, 1, stop).map_err(|e| refused(&e))?;
            let frame = table.seal();
            let tiles: Vec<u32> = (0..stop / TILE as u32).collect();
            let cube = Cube::new_tiled(&table, &frame, &tiles, &[&edges]);
            Some(Graph {
                cube: RefCell::new(cube.map_err(|e| refused(&e))?),
                table,
                asked: RefCell::default(),
            })
        };
        let [one, other] = columns.clone();
        Ok(Self {
            sides: [(one, first), (other, last)],
            second,
            rows: pairs.len(),
            graph,
        })
    }

    /// What `id` of the column `one` stands with in the other column, ascending. `None`
    /// where there is no such column, or the cube has no answer.
    pub(crate) fn of(&self, one: &str, id: i64) -> Option<Vec<i64>> {
        let side = self.sides.iter().position(|(column, _)| column == one)?;
        let first = [0, self.second];
        let (Some(graph), Ok(at)) = (&self.graph, self.sides[side].1.binary_search(&id)) else {
            return Some(Vec::new());
        };
        let at = u32::try_from(at + first[side]).ok()?;
        let mut cube = graph.cube.borrow_mut();
        let known = graph.asked.borrow().get(&at).copied();
        let set = match known {
            Some(set) => set,
            None => {
                let set = cube.add_set(&graph.table, &[at]).ok()?;
                graph.asked.borrow_mut().insert(at, set);
                set
            }
        };
        let (way, others) = match side {
            0 => (ReachDir::Forward, 1),
            _ => (ReachDir::Backward, 0),
        };
        let to = SetExpr::column(0, others);
        // The record itself is among those that are reached.
        let reached = SetExpr::and(
            SetExpr::reach_dir(0, way, SetExpr::Set(set), to.clone()),
            to,
        );
        let mask = cube.set_mask(&graph.table, &reached).ok()?;
        let (from, ids) = (
            first[usize::from(others)],
            &self.sides[usize::from(others)].1,
        );
        let mut list = Vec::new();
        for (word, at) in mask.iter().zip((0..).step_by(64)) {
            let mut bits = *word;
            while bits != 0 {
                list.push(*ids.get(at + bits.trailing_zeros() as usize - from)?);
                bits &= bits - 1;
            }
        }
        Some(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each number with those that it divides, over more than one tile on both sides.
    #[test]
    fn a_step_leads_to_the_other_side() {
        let divides = |a: i64, b: i64| b % a == 0;
        let pairs = (1..=300).flat_map(|a| (1..=700).map(move |b| (a, b)));
        let pairs: Vec<(i64, i64)> = pairs.filter(|(a, b)| divides(*a, *b)).collect();
        let columns = ["a", "b"].map(str::to_owned);
        let joined = Joined::of_pairs(&columns, &pairs).unwrap();
        for id in [1, 2, 7, 255, 256, 257, 300, 301, 700, 701] {
            let of = |list: std::ops::RangeInclusive<i64>, is: &dyn Fn(i64) -> bool| {
                list.filter(|other| is(*other)).collect::<Vec<_>>()
            };
            let multiples = match id {
                ..=300 => of(1..=700, &|b| divides(id, b)),
                _ => Vec::new(),
            };
            let divisors = match id {
                ..=700 => of(1..=300, &|a| divides(a, id)),
                _ => Vec::new(),
            };
            for _ in 0..2 {
                assert_eq!(joined.of("a", id), Some(multiples.clone()), "{id}");
                assert_eq!(joined.of("b", id), Some(divisors.clone()), "{id}");
            }
        }
        assert_eq!(joined.of("c", 1), None);
        let none = Joined::of_pairs(&columns, &[]).unwrap();
        assert_eq!(none.of("b", 1), Some(Vec::new()));
    }
}
