//! Append-only codebook: every harvested name gets a fixed `(group, code)`.
//!
//! A group is a part_of bucket (the owning class plus the member kind, or a
//! small vocabulary such as `exc` or `predicate`). A code is the name's `u8`
//! position in its group. A 12-byte facet reads these `u8` codes in place.
//!
//! The one-shot transcode froze the codebook in `data/codebook.tsv`; from then
//! on it only grows:
//!
//! - a name already in the codebook keeps its group and code forever;
//! - a new name takes the next free code in its group;
//! - a group that reaches 256 continues in `<group>#2`, `<group>#3`, …;
//! - nothing is removed or reordered, so persisted codes never move.
//!
//! The compile-time tables in `codebook_gen.rs` are generated from the TSV
//! (`to_rust`), never written by hand.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// Codes per group: one `u8`.
pub const GROUP_CAP: usize = 256;

/// One codebook line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// `part_of` bucket, e.g. `account_move.fn`.
    pub group: String,
    /// position in the group.
    pub code: u8,
    /// the harvested name, e.g. `odoo:account_move._post`.
    pub name: String,
}

/// The codebook: lines in append order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Codebook {
    /// every line, in the order it was appended.
    pub entries: Vec<Entry>,
}

/// Errors reading a codebook or a harvest.
#[derive(Debug, PartialEq, Eq)]
pub enum CodebookError {
    /// a TSV line that is not `group \t code \t name`.
    BadLine(usize),
    /// a harvest line that is not a JSON triple.
    BadTriple(usize),
    /// one name classified into two different base groups.
    Conflict(String, String, String),
    /// a name listed twice in the TSV.
    Duplicate(String),
    /// a line whose code is not the next code of its group.
    OutOfOrder(usize),
}

/// Normalizes an Odoo model name: `account.journal` → `odoo:account_journal`.
fn model_name(model: &str) -> String {
    format!("odoo:{}", model.replace('.', "_"))
}

/// The model part of `odoo:<model>` or `odoo:<model>.<member>`.
fn model_of(name: &str) -> &str {
    let body = name.strip_prefix("odoo:").unwrap_or(name);
    body.split('.').next().unwrap_or(body)
}

/// A harvest's names, each in its base group, and the role disagreements
/// that a declared type settled.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Classified {
    /// name -> base group.
    pub groups: BTreeMap<String, String>,
    /// `(name, declared group, inferred group)`: the name's own `rdf:type`
    /// says one kind, a triple that uses it implies another. The declared one
    /// is kept; this list is harvest slag to melt in ruff.
    pub slag: Vec<(String, String, String)>,
}

/// Classifies every name a harvest mentions into its base group.
///
/// A name's own `rdf:type` (declared) wins over a role a triple implies
/// (inferred); a disagreement between the two is recorded in `slag`.
/// Rules (data in, no hand list):
/// - a subject typed `ogit:Function`, and every object of `has_function` and
///   `emitted_by`, is `<model>.fn`;
/// - a subject typed `ogit:Property` is `<model>.field`;
/// - an object of `reads_field` or `depends_on` is an observation, not a
///   declaration: a method loaded `self.x`, or `@api.depends` named `x`. It
///   never decides a name's kind. If nothing else gives the name a kind, it is
///   `<model>.ref` (a referenced member of unknown kind), or `<model>.path` when
///   it is dotted (`company_id.country_code`: a relation traversal);
/// - a subject typed `ogit:ObjectType`, and every object of `inherits_from`
///   and `target` (normalized), is `class`;
/// - an `inverse_name` object is a field of the subject's `target` model;
/// - an undeclared member subject takes its kind from its role: subject of
///   `reads_field`, `raises` or `validation_kind` is a `fn`, of `emitted_by`,
///   `target` or `inverse_name` a `field` (`depends_on` names both kinds);
/// - `raises` objects are `exc`, `rdf:type` objects `ogit`,
///   `validation_kind` objects `validation_kind`, predicates `predicate`.
///
/// # Errors
///
/// `BadTriple` for a line that does not parse, `Conflict` when two inferred
/// roles put one undeclared name in two groups.
///
/// # Examples
///
/// ```
/// use od_ontology::codebook::classify;
/// let h = r#"{"s":"odoo:m","p":"has_function","o":"odoo:m._post","f":1.0,"c":1.0}"#;
/// let c = classify(h).unwrap();
/// assert_eq!(c.groups["odoo:m._post"], "m.fn");
/// assert_eq!(c.groups["odoo:m"], "class");
/// ```
pub fn classify(ndjson: &str) -> Result<Classified, CodebookError> {
    let mut rows = Vec::new();
    for (i, line) in ndjson.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: serde_json::Value =
            serde_json::from_str(line).map_err(|_| CodebookError::BadTriple(i + 1))?;
        let get = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_owned);
        match (get("s"), get("p"), get("o")) {
            (Some(s), Some(p), Some(o)) => rows.push((s, p, o)),
            _ => return Err(CodebookError::BadTriple(i + 1)),
        }
    }
    let targets: BTreeMap<&str, &str> = rows
        .iter()
        .filter(|(_, p, _)| p == "target")
        .map(|(s, _, o)| (s.as_str(), o.as_str()))
        .collect();

    let member = |name: &str, kind: &str| format!("{}.{kind}", model_of(name));
    // Declared kinds first: a member's own rdf:type.
    let mut declared: BTreeMap<String, String> = BTreeMap::new();
    for (s, p, o) in &rows {
        if p == "rdf:type" && s.contains('.') {
            let kind = match o.as_str() {
                "ogit:Function" => "fn",
                "ogit:Property" => "field",
                _ => continue,
            };
            declared.insert(s.clone(), member(s, kind));
        }
    }
    let mut slag = Vec::new();
    let mut out: BTreeMap<String, String> = declared.clone();
    let mut put = |name: String, group: String| -> Result<(), CodebookError> {
        if let Some(d) = declared.get(&name) {
            if *d != group {
                slag.push((name, d.clone(), group));
            }
            return Ok(());
        }
        match out.get(&name) {
            Some(g) if *g != group => Err(CodebookError::Conflict(name, g.clone(), group)),
            Some(_) => Ok(()),
            None => {
                out.insert(name, group);
                Ok(())
            }
        }
    };
    let mut observed: Vec<&String> = Vec::new();
    for (s, p, o) in &rows {
        put(p.clone(), "predicate".to_owned())?;
        if s.contains('.') {
            // An undeclared member subject: its kind follows from the role it
            // plays (a method reads, raises and validates; a field is emitted
            // by, targets and inverses). `depends_on` is left out: both a
            // computed field and an `@api.depends` method can be its subject.
            match p.as_str() {
                "reads_field" | "raises" | "validation_kind" => put(s.clone(), member(s, "fn"))?,
                "emitted_by" | "target" | "inverse_name" => {
                    put(s.clone(), member(s, "field"))?;
                }
                _ => {}
            }
        } else {
            put(s.clone(), "class".to_owned())?;
        }
        match p.as_str() {
            "rdf:type" => put(o.clone(), "ogit".to_owned())?,
            "has_function" | "emitted_by" => put(o.clone(), member(o, "fn"))?,
            "reads_field" | "depends_on" => observed.push(o),
            "inherits_from" => put(o.clone(), "class".to_owned())?,
            "target" => put(model_name(o), "class".to_owned())?,
            "inverse_name" => {
                if let Some(t) = targets.get(s.as_str()) {
                    let name = format!("{}.{o}", model_name(t));
                    put(name.clone(), member(&name, "field"))?;
                } else {
                    put(o.clone(), "inverse_name".to_owned())?;
                }
            }
            "raises" => put(o.clone(), "exc".to_owned())?,
            "validation_kind" => put(o.clone(), "validation_kind".to_owned())?,
            _ => put(o.clone(), "other".to_owned())?,
        }
    }
    drop(put);
    // Observations fill only names no declaration or role has given a kind.
    for o in observed {
        if !out.contains_key(o) {
            let dotted = o
                .strip_prefix("odoo:")
                .and_then(|b| b.split_once('.'))
                .is_some_and(|(_, m)| m.contains('.'));
            out.insert(o.clone(), member(o, if dotted { "path" } else { "ref" }));
        }
    }
    slag.sort();
    slag.dedup();
    Ok(Classified { groups: out, slag })
}

impl Codebook {
    /// Reads `group \t code \t name` lines; `#` lines are comments.
    ///
    /// # Errors
    ///
    /// `BadLine` for a malformed line, `Duplicate` for a name listed twice,
    /// `OutOfOrder` for a code that is not its group's next one (a renumbered
    /// or reordered line).
    pub fn from_tsv(tsv: &str) -> Result<Self, CodebookError> {
        let mut entries = Vec::new();
        let mut seen = BTreeSet::new();
        let mut next_code: BTreeMap<String, usize> = BTreeMap::new();
        for (i, line) in tsv.lines().enumerate() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut it = line.split('\t');
            let (Some(group), Some(code), Some(name), None) =
                (it.next(), it.next(), it.next(), it.next())
            else {
                return Err(CodebookError::BadLine(i + 1));
            };
            let code: u8 = code.parse().map_err(|_| CodebookError::BadLine(i + 1))?;
            if !seen.insert(name.to_owned()) {
                return Err(CodebookError::Duplicate(name.to_owned()));
            }
            // Append-only shape: each group's codes run 0, 1, 2, … in file order.
            let expected = next_code.entry(group.to_owned()).or_insert(0usize);
            if usize::from(code) != *expected {
                return Err(CodebookError::OutOfOrder(i + 1));
            }
            *expected += 1;
            entries.push(Entry {
                group: group.to_owned(),
                code,
                name: name.to_owned(),
            });
        }
        Ok(Self { entries })
    }

    /// Writes the codebook as TSV under a header naming the harvest pin.
    #[must_use]
    pub fn to_tsv(&self, pin: &str) -> String {
        let mut s =
            format!("# od-ontology codebook, append-only. pin: {pin}\n# group\tcode\tname\n");
        for e in &self.entries {
            let _ = writeln!(s, "{}\t{}\t{}", e.group, e.code, e.name);
        }
        s
    }

    /// The `(group, code)` of a name, if it is in the codebook.
    #[must_use]
    pub fn code_of(&self, name: &str) -> Option<(&str, u8)> {
        self.entries
            .iter()
            .find(|e| e.name == name)
            .map(|e| (e.group.as_str(), e.code))
    }

    /// The `(code, name)` entries of `group`, in code order.
    pub fn page<'a>(&'a self, group: &'a str) -> impl Iterator<Item = (u8, &'a str)> + 'a {
        self.entries
            .iter()
            .filter(move |e| e.group == group)
            .map(|e| (e.code, e.name.as_str()))
    }

    /// Appends every classified name that is not yet in the codebook.
    ///
    /// Existing lines are untouched. New names go to the end of their base
    /// group, in name order, spilling into `<group>#2`, `#3`, … at 256.
    ///
    /// # Panics
    ///
    /// Never: a slot is reset before it reaches [`GROUP_CAP`].
    pub fn extend(&mut self, classified: &BTreeMap<String, String>) {
        let known: BTreeSet<String> = self.entries.iter().map(|e| e.name.clone()).collect();
        // next free slot per base group: (continuation index, next code)
        let mut next: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for e in &self.entries {
            let (base, k) = split_continuation(&e.group);
            let slot = next.entry(base.to_owned()).or_insert((k, 0));
            if k > slot.0 {
                *slot = (k, 0);
            }
            if k == slot.0 {
                slot.1 = slot.1.max(usize::from(e.code) + 1);
            }
        }
        for (name, base) in classified {
            if known.contains(name) {
                continue;
            }
            let slot = next.entry(base.clone()).or_insert((1, 0));
            if slot.1 == GROUP_CAP {
                *slot = (slot.0 + 1, 0);
            }
            let group = if slot.0 == 1 {
                base.clone()
            } else {
                format!("{base}#{}", slot.0)
            };
            let code = u8::try_from(slot.1).expect("slot below GROUP_CAP");
            self.entries.push(Entry {
                group,
                code,
                name: name.clone(),
            });
            slot.1 += 1;
        }
    }

    /// Emits the compile-time tables: one `(group, names)` row per group,
    /// each names slice indexed by code.
    #[must_use]
    pub fn to_rust(&self, pin: &str) -> String {
        let mut groups: BTreeMap<&str, Vec<(u8, &str)>> = BTreeMap::new();
        for e in &self.entries {
            groups.entry(&e.group).or_default().push((e.code, &e.name));
        }
        let mut s = String::from(
            "// @generated by od_ontology::codebook::Codebook::to_rust from data/codebook.tsv.\n\
             // Do not edit: regenerate with OD_CODEBOOK_WRITE=1 cargo test -p od-ontology --test codebook.\n\n",
        );
        let _ = writeln!(
            s,
            "/// Harvest pin the codebook was frozen against.\npub const PIN: &str = {pin:?};\n"
        );
        s.push_str("/// `(group, names)`; a name's code is its index.\npub const GROUPS: &[(&str, &[&str])] = &[\n");
        for (g, mut names) in groups {
            names.sort_by_key(|(c, _)| *c);
            let _ = writeln!(s, "    ({g:?}, &[");
            for (_, n) in names {
                let _ = writeln!(s, "        {n:?},");
            }
            s.push_str("    ]),\n");
        }
        s.push_str("];\n");
        s
    }
}

/// `account_move.field#2` → (`account_move.field`, 2); no suffix → 1.
fn split_continuation(group: &str) -> (&str, usize) {
    match group.rsplit_once('#') {
        Some((base, k)) => match k.parse() {
            Ok(k) => (base, k),
            Err(_) => (group, 1),
        },
        None => (group, 1),
    }
}
