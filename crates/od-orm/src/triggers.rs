//! In which order Odoo marks what a change makes due, which is the order that
//! it is computed in: the trigger trees of its registry, read from the table
//! that `scripts/oracle/export_registry.py` writes.

use std::collections::{BTreeMap, HashMap};

/// A field: its model and its name.
pub type Id = (String, String);

/// What a change makes due on the same record, and by the relation that leads
/// back to them, on others.
#[derive(Debug, Default)]
struct Tree {
    root: Vec<Id>,
    below: Vec<(Id, Tree)>,
}

fn id(text: &serde_json::Value) -> Option<Id> {
    let (model, name) = text.as_str()?.rsplit_once('.')?;
    Some((model.to_owned(), name.to_owned()))
}

impl Tree {
    fn read(json: &serde_json::Value) -> Option<Self> {
        let [root, below] = &json.as_array()?[..] else {
            return None;
        };
        let below = below.as_array()?.iter().map(|part| {
            let [by, tree] = &part.as_array()?[..] else {
                return None;
            };
            Some((id(by)?, Self::read(tree)?))
        });
        Some(Self {
            root: root.as_array()?.iter().map(id).collect::<Option<_>>()?,
            below: below.collect::<Option<_>>()?,
        })
    }
}

/// The trees of some fields as one: `TriggerTree.merge`, and then the order in
/// which `_modified_triggers` goes through it.
fn flatten<'a>(trees: &[&'a Tree], out: &mut Vec<&'a Id>) {
    out.extend(trees.iter().flat_map(|tree| &tree.root));
    let mut below: Vec<(&Id, Vec<&Tree>)> = Vec::new();
    for (by, tree) in trees.iter().flat_map(|tree| &tree.below) {
        match below.iter_mut().find(|(known, _)| *known == by) {
            Some((_, same)) => same.push(tree),
            None => below.push((by, vec![tree])),
        }
    }
    for (_, trees) in below {
        flatten(&trees, out);
    }
}

/// A field that a change makes due, and the relations that lead back from
/// what changed to the records it is due on, the nearest first.
pub(crate) type Branch = (Id, Vec<Id>);

/// As [`flatten`], with the way to each field, and each field as often as
/// `_modified_triggers` comes to it.
fn branches<'a>(trees: &[&'a Tree], way: &mut Vec<&'a Id>, out: &mut Vec<Branch>) {
    for due in trees.iter().flat_map(|tree| &tree.root) {
        out.push((due.clone(), way.iter().map(|by| (*by).clone()).collect()));
    }
    let mut below: Vec<(&Id, Vec<&Tree>)> = Vec::new();
    for (by, tree) in trees.iter().flat_map(|tree| &tree.below) {
        match below.iter_mut().find(|(known, _)| *known == by) {
            Some((_, same)) => same.push(tree),
            None => below.push((by, vec![tree])),
        }
    }
    for (by, trees) in below {
        way.push(by);
        branches(&trees, way, out);
        way.pop();
    }
}

/// The trees of all fields that something depends on.
#[derive(Debug, Default)]
pub struct Triggers(BTreeMap<Id, Tree>);

impl Triggers {
    /// Parses the exported table. The error names the line.
    pub fn parse(text: &str) -> Result<Self, String> {
        let lines = text.lines().filter(|l| !l.starts_with('#')).skip(1);
        let trees = lines.map(|line| {
            let read = || {
                let (field, tree) = line.split_once('\t')?;
                let tree = Tree::read(&serde_json::from_str(tree).ok()?)?;
                Some((id(&field.into())?, tree))
            };
            read().ok_or_else(|| format!("no trigger tree: {line}"))
        });
        trees.collect::<Result<_, _>>().map(Self)
    }

    /// What a change of these fields of one model makes due, in the order in
    /// which Odoo comes to it when they change together.
    pub(crate) fn branches(&self, model: &str, names: &[&str]) -> Vec<Branch> {
        let field = |name: &&str| self.0.get(&(model.to_owned(), (*name).to_owned()));
        let trees: Vec<&Tree> = names.iter().filter_map(field).collect();
        let mut out = Vec::new();
        branches(&trees, &mut Vec::new(), &mut out);
        out
    }

    /// What a change of a field makes due, on any record.
    pub(crate) fn after(&self, model: &str, name: &str) -> Vec<&Id> {
        let tree = self.0.get(&(model.to_owned(), name.to_owned()));
        let mut all = Vec::new();
        flatten(&tree.into_iter().collect::<Vec<_>>(), &mut all);
        all
    }

    /// The place of each field that is due after a change of these. Odoo goes
    /// through `relations` before it changes anything, and then through `names`,
    /// which are all of them.
    pub(crate) fn places(
        &self,
        model: &str,
        relations: &[&str],
        names: &[&str],
    ) -> HashMap<Id, usize> {
        let field = |name: &&str| self.0.get(&(model.to_owned(), (*name).to_owned()));
        let mut order = Vec::new();
        for names in [relations, names] {
            let trees: Vec<&Tree> = names.iter().filter_map(field).collect();
            flatten(&trees, &mut order);
        }
        let mut places = HashMap::new();
        for (place, id) in order.into_iter().enumerate() {
            places.entry(id.clone()).or_insert(place);
        }
        places
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_on_the_same_record_comes_first() {
        let table = "field\ttree\n\
            m.a\t[[\"m.x\"],[[\"m.of\",[[\"m.y\"],[]]],[\"n.of\",[[\"n.z\"],[]]]]]\n\
            m.b\t[[\"m.w\",\"m.x\"],[[\"n.of\",[[\"n.v\"],[]]],[\"m.of\",[[\"m.u\"],[]]]]]";
        let triggers = Triggers::parse(table).unwrap();
        let after = |relations: &[&str], names: &[&str]| {
            let mut all: Vec<_> = triggers.places("m", relations, names).into_iter().collect();
            all.sort_by_key(|(_, place)| *place);
            let names = all.into_iter().map(|((_, name), _)| name);
            names.collect::<String>()
        };
        let order = |names: &[&str]| after(&[], names);
        assert_eq!(order(&["a"]), "xyz");
        // By relation, not by which of the two changed.
        assert_eq!(order(&["a", "b"]), "xwyuzv");
        assert_eq!(order(&["c"]), "");
        // Those of a relation come before all.
        assert_eq!(after(&["b"], &["a", "b"]), "wxvuyz");
        assert!(Triggers::parse("field\ttree\nm.a\t[]").is_err());
        // With the way to each, and what two ways lead to is there twice.
        let ways: Vec<String> = triggers
            .branches("m", &["a", "b"])
            .into_iter()
            .map(|((_, due), way)| {
                let way: Vec<&str> = way
                    .iter()
                    .map(|(model, by)| &**model)
                    .zip(way.iter().map(|(_, by)| &**by))
                    .map(|(_, by)| by)
                    .collect();
                format!("{due}<{}", way.join("<"))
            })
            .collect();
        assert_eq!(ways, ["x<", "w<", "x<", "y<of", "u<of", "z<of", "v<of"]);
    }
}
