//! What is known of records, by columns: for each model one for each of its fields, with
//! a word for every 64 records that says which of them have a value there.
//!
//! A name is a place once it was looked up: the model that of its table, the field that of
//! its column, the record that of its row. What a field of a record has takes these three
//! and one bit, however many fields the record has.

use std::collections::BTreeMap;
use std::ops::{Bound, Deref, DerefMut, RangeBounds};

use crate::names::{Named, Names};

/// The tables by the names of their models: `M` is what there is once for a record, `V`
/// what a field has.
pub(crate) type Tables<M, V> = Named<Table<M, V>>;

impl<M, V: Default> Tables<M, V> {
    /// The table of a model, which is a new one when there is none.
    pub(crate) fn table(&mut self, model: &str) -> &mut Table<M, V> {
        self.or_insert_with(model, Table::default)
    }

    /// Forget all records.
    pub(crate) fn clear(&mut self) {
        self.each(|_, table| table.clear());
    }
}

#[derive(Debug)]
struct Column<V> {
    /// By 64 records, which of them have a value. The others have the default.
    known: Vec<u64>,
    values: Vec<V>,
}

impl<V> Default for Column<V> {
    fn default() -> Self {
        Self {
            known: Vec::new(),
            values: Vec::new(),
        }
    }
}

impl<V: Default> Column<V> {
    fn has(&self, row: usize) -> bool {
        let word = self.known.get(row / 64);
        word.is_some_and(|word| word >> (row % 64) & 1 == 1)
    }

    fn get(&self, row: usize) -> Option<&V> {
        self.has(row).then(|| &self.values[row])
    }

    fn get_mut(&mut self, row: usize) -> Option<&mut V> {
        self.has(row).then(|| &mut self.values[row])
    }

    /// The value of a row that has one from now on.
    fn known(&mut self, row: usize) -> &mut V {
        if self.values.len() <= row {
            self.values.resize_with(row + 1, V::default);
            self.known.resize(row / 64 + 1, 0);
        }
        self.known[row / 64] |= 1 << (row % 64);
        &mut self.values[row]
    }

    fn forget(&mut self, row: usize) {
        if self.has(row) {
            self.known[row / 64] &= !(1 << (row % 64));
            self.values[row] = V::default();
        }
    }
}

/// The records of a model.
#[derive(Debug)]
pub(crate) struct Table<M, V> {
    /// The row of each record, by its id.
    at: BTreeMap<i64, u32>,
    rows: Vec<M>,
    /// The record of each row.
    ids: Vec<i64>,
    /// The rows of which the record is gone.
    free: Vec<u32>,
    names: Names,
    columns: Vec<Column<V>>,
}

impl<M, V> Default for Table<M, V> {
    fn default() -> Self {
        Self {
            at: BTreeMap::new(),
            rows: Vec::new(),
            ids: Vec::new(),
            free: Vec::new(),
            names: Names::default(),
            columns: Vec::new(),
        }
    }
}

impl<M, V: Default> Table<M, V> {
    pub(crate) fn contains(&self, id: i64) -> bool {
        self.at.contains_key(&id)
    }

    pub(crate) fn get(&self, id: i64) -> Option<Record<'_, M, V>> {
        let row = *self.at.get(&id)? as usize;
        Some(Record { of: self, row })
    }

    pub(crate) fn get_mut(&mut self, id: i64) -> Option<RecordMut<'_, M, V>> {
        let row = *self.at.get(&id)? as usize;
        Some(RecordMut { of: self, row })
    }

    /// Put a record, without what another one with this id had.
    pub(crate) fn insert(&mut self, id: i64, record: M) {
        self.remove(id);
        self.or_insert_with(id, || record);
    }

    /// The record with this id, which is a new one when there is none.
    pub(crate) fn or_insert_with(
        &mut self,
        id: i64,
        new: impl FnOnce() -> M,
    ) -> RecordMut<'_, M, V> {
        let row = match self.at.get(&id) {
            Some(row) => *row,
            None => {
                let row = match self.free.pop() {
                    Some(row) => {
                        self.rows[row as usize] = new();
                        self.ids[row as usize] = id;
                        row
                    }
                    None => {
                        self.rows.push(new());
                        self.ids.push(id);
                        u32::try_from(self.rows.len() - 1).expect("fewer records")
                    }
                };
                self.at.insert(id, row);
                row
            }
        };
        RecordMut {
            of: self,
            row: row as usize,
        }
    }

    pub(crate) fn remove(&mut self, id: i64) {
        if let Some(row) = self.at.remove(&id) {
            for column in &mut self.columns {
                column.forget(row as usize);
            }
            self.free.push(row);
        }
    }

    fn clear(&mut self) {
        self.at.clear();
        self.rows.clear();
        self.ids.clear();
        self.free.clear();
        // The columns keep their places, for these are asked for again.
        for column in &mut self.columns {
            column.known.clear();
            column.values.clear();
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (i64, Record<'_, M, V>)> {
        self.range(..)
    }

    /// The records with these ids, by id.
    pub(crate) fn range(
        &self,
        ids: impl RangeBounds<i64>,
    ) -> impl Iterator<Item = (i64, Record<'_, M, V>)> {
        let row = |row: u32| Record {
            of: self,
            row: row as usize,
        };
        self.at.range(ids).map(move |(id, at)| (*id, row(*at)))
    }

    /// The same, to change them.
    pub(crate) fn each(
        &mut self,
        ids: impl RangeBounds<i64>,
        mut change: impl FnMut(i64, RecordMut<'_, M, V>),
    ) {
        let mut from: Bound<i64> = ids.start_bound().cloned();
        while let Some((id, row)) = self.at.range((from, Bound::Unbounded)).next() {
            let (id, row) = (*id, *row as usize);
            if !ids.contains(&id) {
                break;
            }
            change(id, RecordMut { of: self, row });
            from = Bound::Excluded(id);
        }
    }

    /// The values by columns, each with the name of its field, its record and what there is
    /// once for that.
    pub(crate) fn values(&self) -> impl Iterator<Item = (&str, i64, &M, &V)> {
        self.names.iter().flat_map(move |(name, at)| {
            let Column { known, values } = &self.columns[at];
            known.iter().enumerate().flat_map(move |(at, word)| {
                let bits =
                    std::iter::successors(Some(*word), |left| Some(left & left.wrapping_sub(1)));
                bits.take_while(|left| *left != 0).map(move |left| {
                    let row = at * 64 + left.trailing_zeros() as usize;
                    (name, self.ids[row], &self.rows[row], &values[row])
                })
            })
        })
    }

    /// Change the values by columns, which come by the names of their fields.
    pub(crate) fn each_column(
        &mut self,
        mut change: impl FnMut(&str, &mut dyn Iterator<Item = &mut V>),
    ) {
        for (name, at) in self.names.iter() {
            let Column { known, values } = &mut self.columns[at];
            let has = |row: usize| known[row / 64] >> (row % 64) & 1 == 1;
            let all = values.iter_mut().enumerate();
            change(name, &mut all.filter(|(row, _)| has(*row)).map(|(_, v)| v));
        }
    }

    /// The values of one field, to give them to many records.
    pub(crate) fn column(&mut self, field: &str) -> Values<'_, M, V> {
        let at = self.names.place(field);
        if at == self.columns.len() {
            self.columns.push(Column::default());
        }
        Values {
            rows: &self.rows,
            column: &mut self.columns[at],
        }
    }

    /// The first id.
    pub(crate) fn first(&self) -> Option<i64> {
        self.at.keys().next().copied()
    }
}

/// What the records of a table have of one field, by their rows ([`RecordMut::row`]).
pub(crate) struct Values<'a, M, V> {
    rows: &'a [M],
    column: &'a mut Column<V>,
}

impl<M, V: Default> Values<'_, M, V> {
    /// What there is once for the record.
    pub(crate) fn own(&self, row: usize) -> &M {
        &self.rows[row]
    }

    pub(crate) fn get(&self, row: usize) -> Option<&V> {
        self.column.get(row)
    }

    pub(crate) fn insert(&mut self, row: usize, value: V) {
        *self.column.known(row) = value;
    }
}

/// A record in its table.
#[derive(Debug)]
pub(crate) struct Record<'a, M, V> {
    of: &'a Table<M, V>,
    row: usize,
}

impl<M, V> Clone for Record<'_, M, V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M, V> Copy for Record<'_, M, V> {}

impl<'a, M, V: Default> Record<'a, M, V> {
    /// What there is once for the record, for as long as its table is.
    pub(crate) fn own(self) -> &'a M {
        &self.of.rows[self.row]
    }

    pub(crate) fn get(self, field: &str) -> Option<&'a V> {
        self.of.columns[self.of.names.at(field)?].get(self.row)
    }

    /// Its values, by the names of their fields.
    pub(crate) fn iter(self) -> impl Iterator<Item = (&'a str, &'a V)> {
        let all = self.of.names.iter();
        all.filter_map(move |(name, at)| Some((name, self.of.columns[at].get(self.row)?)))
    }
}

impl<M, V> Deref for Record<'_, M, V> {
    type Target = M;

    fn deref(&self) -> &M {
        &self.of.rows[self.row]
    }
}

/// A record in its table, to change it.
#[derive(Debug)]
pub(crate) struct RecordMut<'a, M, V> {
    of: &'a mut Table<M, V>,
    row: usize,
}

impl<'a, M, V: Default> RecordMut<'a, M, V> {
    /// Where it stands, until it is removed.
    pub(crate) fn row(&self) -> usize {
        self.row
    }

    pub(crate) fn as_ref(&self) -> Record<'_, M, V> {
        Record {
            of: self.of,
            row: self.row,
        }
    }

    pub(crate) fn into_value(self, field: &str) -> Option<&'a mut V> {
        self.of.columns[self.of.names.at(field)?].get_mut(self.row)
    }

    pub(crate) fn insert(&mut self, field: &str, value: V) {
        let row = self.row;
        self.of.column(field).insert(row, value);
    }

    /// The value of a field, which is `new` when it has none.
    pub(crate) fn or_insert_with(&mut self, field: &str, new: impl FnOnce() -> V) -> &mut V {
        let row = self.row;
        let column = self.of.column(field).column;
        if !column.has(row) {
            *column.known(row) = new();
        }
        &mut column.values[row]
    }

    /// Change the values, by the names of their fields.
    pub(crate) fn each(&mut self, mut change: impl FnMut(&str, &mut V)) {
        for (name, at) in self.of.names.iter() {
            if let Some(value) = self.of.columns[at].get_mut(self.row) {
                change(name, value);
            }
        }
    }

    /// Forget the values that `keeps` says no to, and whether any is left.
    pub(crate) fn retain(&mut self, mut keeps: impl FnMut(&str, &V) -> bool) -> bool {
        let mut any = false;
        for (name, at) in self.of.names.iter() {
            let column = &mut self.of.columns[at];
            match column.get(self.row) {
                Some(value) if keeps(name, value) => any = true,
                Some(_) => column.forget(self.row),
                None => {}
            }
        }
        any
    }
}

impl<M, V> Deref for RecordMut<'_, M, V> {
    type Target = M;

    fn deref(&self) -> &M {
        &self.of.rows[self.row]
    }
}

impl<M, V> DerefMut for RecordMut<'_, M, V> {
    fn deref_mut(&mut self) -> &mut M {
        &mut self.of.rows[self.row]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records on both sides of a word, and one whose row another one had before.
    #[test]
    fn a_column_says_which_records_have_a_value() {
        let mut all: Tables<&str, i64> = Tables::default();
        let table = all.table("b");
        for id in (1..=130).rev() {
            let mut record = table.or_insert_with(id, || "made");
            if id % 3 == 0 {
                record.insert("z", id);
            }
            record.insert("a@1", -id);
        }
        let has = |table: &Table<&str, i64>, field| -> Vec<i64> {
            let all = table.range(1..);
            all.filter(|(_, record)| record.get(field).is_some())
                .map(|(id, _)| id)
                .collect()
        };
        let thirds: Vec<i64> = (1..=43).map(|n| n * 3).collect();
        assert_eq!(has(table, "z"), thirds);
        assert!(has(table, "a").is_empty());

        // Its row is free, and what comes there has nothing of it.
        table.remove(66);
        assert!(table.get(66).is_none());
        table.insert(-5, "new");
        let new = table.get(-5).unwrap();
        assert_eq!((*new, new.iter().count()), ("new", 0));
        assert_eq!((table.first(), table.rows.len()), (Some(-5), 130));

        // The names come in their order, not in that of their columns.
        let of_three: Vec<_> = table.get(3).unwrap().iter().collect();
        assert_eq!(of_three, [("a@1", &-3), ("z", &3)]);

        let of_one: Vec<_> = table.values().filter(|(_, id, ..)| *id == 129).collect();
        assert_eq!(
            of_one,
            [("a@1", 129, &"made", &-129), ("z", 129, &"made", &129)]
        );
        assert_eq!(table.values().count(), 129 + 42);

        let mut seen = Vec::new();
        table.each(..=2, |id, mut record| {
            let any = record.retain(|field, _| field == "z");
            seen.push((id, any));
        });
        assert_eq!(seen, [(-5, false), (1, false), (2, false)]);
        assert_eq!(has(table, "a@1").len(), 127);

        table.each_column(|field, values| {
            if field == "z" {
                values.for_each(|value| *value = 0);
            }
        });
        let sum = |field| -> i64 { table.iter().filter_map(|(_, r)| r.get(field)).sum() };
        assert_eq!(sum("z"), 0);
        assert_eq!(sum("a@1"), -(3..=130).sum::<i64>() + 66);

        *table.get_mut(6).unwrap().into_value("z").unwrap() = 7;
        assert_eq!(
            *table
                .or_insert_with(6, || "again")
                .or_insert_with("z", || 8),
            7
        );
        all.table("a");
        assert_eq!(
            all.iter().map(|(name, _)| name).collect::<Vec<_>>(),
            ["a", "b"]
        );
        all.clear();
        assert!(all.get("b").unwrap().get(6).is_none());
        all.table("b").insert(6, "after");
        assert_eq!(all.get("b").unwrap().get(6).unwrap().get("z"), None);
    }
}
