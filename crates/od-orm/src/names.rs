//! What is kept by the names of models, fields and methods. A name is hashed once and is a
//! place from then on; the names in their order are for those that need all of them.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// A hash for the short names of models and fields, which nobody outside chooses.
#[derive(Default)]
pub(crate) struct Short(u64);

impl Short {
    fn mix(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Hasher for Short {
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            self.mix(u64::from_le_bytes(*word));
        }
        let mut last = [0; 8];
        last[..rest.len()].copy_from_slice(rest);
        // How many there are keeps a name apart from the same one with zeros.
        self.mix(u64::from_le_bytes(last) ^ (bytes.len() as u64) << 56);
    }

    fn write_u8(&mut self, byte: u8) {
        self.mix(byte.into());
    }

    fn finish(&self) -> u64 {
        // The map takes the highest bits and the lowest ones.
        self.0 ^ self.0 >> 32
    }
}

/// The places of names, in the order in which these came.
#[derive(Debug, Default, Clone)]
pub(crate) struct Names {
    at: HashMap<Box<str>, u32, BuildHasherDefault<Short>>,
    /// The places by their names.
    sorted: Vec<(Box<str>, u32)>,
}

impl Names {
    pub(crate) fn at(&self, name: &str) -> Option<usize> {
        self.at.get(name).map(|at| *at as usize)
    }

    /// The place of a name, which gets the next one when it has none.
    pub(crate) fn place(&mut self, name: &str) -> usize {
        if let Some(at) = self.at(name) {
            return at;
        }
        let at = u32::try_from(self.sorted.len()).expect("fewer names");
        self.at.insert(name.into(), at);
        let before = self.sorted.partition_point(|(other, _)| **other < *name);
        self.sorted.insert(before, (name.into(), at));
        at as usize
    }

    /// The names with their places, by name.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, usize)> {
        self.sorted.iter().map(|(name, at)| (&**name, *at as usize))
    }
}

/// What each of some names has.
#[derive(Debug, Clone)]
pub(crate) struct Named<V> {
    names: Names,
    values: Vec<V>,
}

impl<V> Default for Named<V> {
    fn default() -> Self {
        Self {
            names: Names::default(),
            values: Vec::new(),
        }
    }
}

impl<V> Named<V> {
    pub(crate) fn get(&self, name: &str) -> Option<&V> {
        self.names.at(name).map(|at| &self.values[at])
    }

    pub(crate) fn get_mut(&mut self, name: &str) -> Option<&mut V> {
        self.names.at(name).map(|at| &mut self.values[at])
    }

    pub(crate) fn len(&self) -> usize {
        self.values.len()
    }

    pub(crate) fn insert(&mut self, name: &str, value: V) {
        let at = self.names.place(name);
        match self.values.get_mut(at) {
            Some(known) => *known = value,
            None => self.values.push(value),
        }
    }

    /// What the name has, which is `new` when it has nothing.
    pub(crate) fn or_insert_with(&mut self, name: &str, new: impl FnOnce() -> V) -> &mut V {
        let at = self.names.place(name);
        if at == self.values.len() {
            self.values.push(new());
        }
        &mut self.values[at]
    }

    /// All of them, by name.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, &V)> {
        let all = self.names.iter();
        all.map(|(name, at)| (name, &self.values[at]))
    }

    /// The same, to change them.
    pub(crate) fn each(&mut self, mut change: impl FnMut(&str, &mut V)) {
        for (name, at) in self.names.iter() {
            change(name, &mut self.values[at]);
        }
    }
}
