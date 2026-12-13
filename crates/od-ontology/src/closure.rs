//! The declarations a model's reads can resolve to outside its own file.
//!
//! An Odoo model is assembled from more than its file: other files extend it
//! (`_inherit = 'account.move'`), it inherits mixins (`_inherit = [...]`), it
//! may delegate fields (`_inherits = {...}`), every model inherits `base`
//! (which addons extend), and everything sits on `BaseModel`. Which files
//! take part depends on the installed modules, so the closure is bounded by
//! the declaring addon's dependency closure from the manifests: an extension
//! in an addon outside it may or may not be installed, and is not counted.
//!
//! [`Closure`] is that harvest for one model, committed with a sha256 per file
//! ([`committed`]). [`Closure::declarations`] answers where a name is
//! declared, most specific first.
//!
//! The order is the model's effective method resolution order
//! ([`Closure::mro`]), recovered from source by
//! [`crate::effective_mro`]: module load order, Python import order within an
//! addon, `add_to_registry`'s composition of the registry class, and the C3
//! linearization of its bases. Fields of a base reached only through
//! `_inherits` follow, since delegation is not class inheritance and lends
//! fields only. `BaseModel` and its `AbstractModel` / `Model` subclasses come
//! last ([`Closure::is_framework_member`]).
//!
//! When the order could not be derived ([`Closure::mro_refusals`] says why),
//! declarations come in the fallback order: the model's own class
//! attributes, files that extend the model, its bases by inheritance distance
//! and then by latest-loaded addon, delegated bases, and files that extend
//! `base`. That fallback is right between those groups and between the files
//! of one model, and not between two models of one group: a consumer that
//! needs that distinction reads [`Declaration::mro_index`], which is `None`
//! for every declaration of a fallback order.
//!
//! A name the closure does not declare is not thereby absent: it may come
//! from an addon outside the closure or be built dynamically. The crosswalk
//! keeps it unresolved and makes it slag.
//!
//! The harvest (`harvest`, feature `cli`) reads Python with ruff (the same
//! frontend as the ore) and parses class bodies for what the ore does not
//! carry: class attributes, and whether each base came from `_inherit` or
//! `_inherits`.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::ore_crosswalk::InheritKind;

/// The committed closure of `account_move` at [`crate::pinned_ore::ODOO_REV`].
pub const CLOSURE_JSON: &str = include_str!("../../../data/account_move.9cd6f090.closure.json");

/// Why a model declaration is in the closure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Role {
    /// The model's own file. Only its class attributes are used: its fields
    /// and methods are the ore.
    Model,
    /// Another file that extends the model.
    ModelExtension,
    /// A base reached along `_inherit`: fields and methods are inherited.
    Base,
    /// A base reached only along `_inherits`: its fields are delegated, its
    /// methods are not inherited.
    DelegatedBase,
    /// A file that extends `base`, the model every model inherits.
    BaseExtension,
}

/// What one file declares for one model of the closure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelDecl {
    /// The model, underscore-normalised (`mail_thread`).
    pub model: String,
    pub role: Role,
    /// `x = fields.K(...)` names, sorted.
    pub fields: Vec<String>,
    /// `def` names, sorted.
    pub methods: Vec<String>,
    /// Other class-body assignments (`_sequence_index = False`), sorted.
    pub attributes: Vec<String>,
    /// `_inherit` entries other than the model itself, underscore-normalised,
    /// in source order (the order `add_to_registry` composes them in).
    pub inherit: Vec<String>,
    /// `_inherits` keys, underscore-normalised.
    pub inherits: Vec<String>,
    /// Inheritance edges from the model to this declaration's model: 0 for
    /// the model, its extensions and `base` extensions, 1 for a base the model
    /// names, 2 for a base of that base, and so on. A nearer declaration
    /// overrides a farther one.
    pub hops: u32,
}

/// One harvested file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClosureFile {
    /// Path relative to the Odoo checkout.
    pub path: String,
    pub addon: String,
    /// The addon's depth in the dependency graph: 0 for an addon with no
    /// dependencies, else one more than its deepest dependency. Odoo loads an
    /// addon after its dependencies, so of two declarations of one model at
    /// the same distance, the higher rank overrides.
    pub load_rank: u32,
    pub sha256: String,
    pub models: Vec<ModelDecl>,
}

/// The members of `BaseModel`, `AbstractModel` and `Model`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Framework {
    pub path: String,
    pub sha256: String,
    /// `def`s, class-body assignments and annotations, and `__slots__`
    /// entries, sorted and distinct.
    pub members: Vec<String>,
}

/// The closure of one model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Closure {
    pub source_commit: String,
    pub ruff_rev: String,
    /// The model, underscore-normalised.
    pub model: String,
    /// The model's own file, relative to the checkout.
    pub model_file: String,
    /// The model's own class attributes and declared bases.
    pub primary: ModelDecl,
    /// The declaring addon's dependency closure, sorted.
    pub addons: Vec<String>,
    /// Every file with a declaration in the closure, sorted by path.
    pub files: Vec<ClosureFile>,
    pub framework: Framework,
    /// The model's effective method resolution order over its definition
    /// classes, most specific first ([`crate::effective_mro`]). Empty when it
    /// could not be derived.
    #[serde(default)]
    pub mro: Vec<MroEntry>,
    /// Why [`Self::mro`] is empty. Empty when it was derived.
    #[serde(default)]
    pub mro_refusals: Vec<String>,
}

/// One definition class of a model's effective method resolution order.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MroEntry {
    /// The file the class is in, relative to the checkout.
    pub path: String,
    /// The model the class defines or extends, underscore-normalised.
    pub model: String,
    /// The class's index among the registered model classes of its file.
    pub class: u32,
}

/// What kind of member a declaration is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub enum DeclKind {
    Field,
    Method,
    Attribute,
}

/// One place a name is declared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Declaration {
    pub kind: DeclKind,
    pub role: Role,
    pub model: String,
    pub path: String,
    /// The declaring class's position in [`Closure::mro`]: `Some` for an
    /// inherited declaration of a derived order, `None` for a delegated field
    /// and for every declaration of a fallback order.
    pub mro_index: Option<u32>,
}

/// The committed closure of `account_move`.
///
/// # Errors
///
/// When the committed JSON does not parse.
pub fn committed() -> Result<Closure, serde_json::Error> {
    serde_json::from_str(CLOSURE_JSON)
}

impl Closure {
    /// The declaration kind of each base the model's own file names, read
    /// from its class body: the source-qualified witness
    /// [`crate::ore_crosswalk::crosswalk`] takes.
    #[must_use]
    pub fn inherit_witness(&self) -> BTreeMap<String, InheritKind> {
        let mut witness = BTreeMap::new();
        for base in &self.primary.inherits {
            witness.insert(base.clone(), InheritKind::Inherits);
        }
        for base in &self.primary.inherit {
            witness.insert(base.clone(), InheritKind::Inherit);
        }
        witness
    }

    /// Every declaration of `name` in the closure, most specific first, in
    /// the order of the module documentation: the effective method resolution
    /// order when it was derived, else the fallback order. A method or
    /// attribute of a [`Role::DelegatedBase`] is not inherited and is not
    /// returned.
    #[must_use]
    pub fn declarations(&self, name: &str) -> Vec<Declaration> {
        if self.mro.is_empty() {
            return self.fallback_declarations(name);
        }
        let mut found = Vec::new();
        let mut placed: BTreeSet<(&str, &str)> = BTreeSet::new();
        for (i, e) in self.mro.iter().enumerate() {
            let index = u32::try_from(i).ok();
            let decl = if e.path == self.model_file && e.model == self.model {
                Some((&self.primary, self.model_file.as_str()))
            } else {
                self.files
                    .iter()
                    .filter(|f| f.path == e.path)
                    .flat_map(|f| f.models.iter().map(move |d| (d, f.path.as_str())))
                    // A declaration whose role is delegation lends fields
                    // only, even if the order lists its model.
                    .find(|(d, _)| d.model == e.model && d.role != Role::DelegatedBase)
            };
            if let Some((decl, path)) = decl {
                placed.insert((path, decl.model.as_str()));
                push_declarations(&mut found, decl, path, name, index);
            }
        }
        // Delegated fields, then anything the order did not place.
        for d in self.fallback_declarations(name) {
            let delegated = d.role == Role::DelegatedBase;
            if delegated || !placed.contains(&(d.path.as_str(), d.model.as_str())) {
                found.push(d);
            }
        }
        found
    }

    /// [`Self::declarations`] in the fallback order: by role, then within a
    /// role the nearest model ([`ModelDecl::hops`]), then the latest-loaded
    /// addon ([`ClosureFile::load_rank`]).
    fn fallback_declarations(&self, name: &str) -> Vec<Declaration> {
        let mut found = Vec::new();
        let mut push = |decl: &ModelDecl, path: &str| {
            let delegated = decl.role == Role::DelegatedBase;
            for (kind, names) in [
                (DeclKind::Field, &decl.fields),
                (DeclKind::Method, &decl.methods),
                (DeclKind::Attribute, &decl.attributes),
            ] {
                if (kind == DeclKind::Field || !delegated)
                    && names.binary_search_by(|n| n.as_str().cmp(name)).is_ok()
                {
                    found.push(Declaration {
                        kind,
                        role: decl.role,
                        model: decl.model.clone(),
                        path: path.to_string(),
                        mro_index: None,
                    });
                }
            }
        };
        push(&self.primary, &self.model_file);
        for role in [
            Role::ModelExtension,
            Role::Base,
            Role::DelegatedBase,
            Role::BaseExtension,
        ] {
            let mut decls: Vec<(&ModelDecl, &ClosureFile)> = self
                .files
                .iter()
                .flat_map(|f| f.models.iter().map(move |d| (d, f)))
                .filter(|(d, _)| d.role == role)
                .collect();
            // Nearest first, then the latest-loaded addon, then by path.
            decls.sort_by(|(da, fa), (db, fb)| {
                da.hops
                    .cmp(&db.hops)
                    .then(fb.load_rank.cmp(&fa.load_rank))
                    .then(fa.path.cmp(&fb.path))
            });
            for (decl, file) in decls {
                push(decl, &file.path);
            }
        }
        found
    }

    /// Whether `name` is a member of `BaseModel`, `AbstractModel` or `Model`.
    #[must_use]
    pub fn is_framework_member(&self, name: &str) -> bool {
        self.framework
            .members
            .binary_search_by(|m| m.as_str().cmp(name))
            .is_ok()
    }

    /// The fields the model has from files other than its own: extension,
    /// base, delegated-base and base-extension fields, sorted and distinct.
    #[must_use]
    pub fn fields(&self) -> BTreeSet<&str> {
        self.files
            .iter()
            .flat_map(|f| f.models.iter())
            .flat_map(|d| d.fields.iter().map(String::as_str))
            .collect()
    }
}

/// The declarations of `name` in one model declaration, as found at
/// position `index` of the effective order.
fn push_declarations(
    found: &mut Vec<Declaration>,
    decl: &ModelDecl,
    path: &str,
    name: &str,
    index: Option<u32>,
) {
    for (kind, names) in [
        (DeclKind::Field, &decl.fields),
        (DeclKind::Method, &decl.methods),
        (DeclKind::Attribute, &decl.attributes),
    ] {
        if names.binary_search_by(|n| n.as_str().cmp(name)).is_ok() {
            found.push(Declaration {
                kind,
                role: decl.role,
                model: decl.model.clone(),
                path: path.to_string(),
                mro_index: index,
            });
        }
    }
}

#[cfg(feature = "cli")]
pub use harvest::harvest;

#[cfg(feature = "cli")]
mod harvest {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};

    use ruff_python_ast::{Expr, Stmt};
    use ruff_python_parser::parse_module;
    use sha2::{Digest, Sha256};

    use super::{Closure, ClosureFile, Framework, ModelDecl, Role};

    /// Directories under an addon that hold no model code.
    const SKIPPED_DIRS: &[&str] = &["tests", "migrations", "upgrades", "static", "__pycache__"];

    /// What the class bodies of one file declare for one model, beyond the
    /// fields and methods ruff harvests.
    #[derive(Default)]
    struct ClassFacts {
        attributes: BTreeSet<String>,
        /// In source order, first occurrence kept.
        inherit: Vec<String>,
        inherits: BTreeSet<String>,
    }

    fn string_items(expr: &Expr) -> Vec<String> {
        match expr {
            Expr::StringLiteral(s) => vec![s.value.to_str().to_string()],
            Expr::List(l) => l.elts.iter().flat_map(string_items).collect(),
            Expr::Tuple(t) => t.elts.iter().flat_map(string_items).collect(),
            _ => Vec::new(),
        }
    }

    fn is_fields_call(expr: &Expr) -> bool {
        matches!(expr, Expr::Call(c)
            if matches!(&*c.func, Expr::Attribute(a)
                if matches!(&*a.value, Expr::Name(n) if n.id.as_str() == "fields")))
    }

    /// Class-body facts per model, with ruff's model-identity rule: `_name`,
    /// else the first `_inherit`, dots to underscores.
    fn class_facts(source: &str) -> Result<BTreeMap<String, ClassFacts>, String> {
        let parsed = parse_module(source).map_err(|e| e.to_string())?;
        let mut out: BTreeMap<String, ClassFacts> = BTreeMap::new();
        for stmt in &parsed.syntax().body {
            let Stmt::ClassDef(class) = stmt else {
                continue;
            };
            let mut name = None;
            let mut inherit = Vec::new();
            let mut inherits = Vec::new();
            let mut attributes = BTreeSet::new();
            for s in &class.body {
                let Stmt::Assign(assign) = s else { continue };
                for target in &assign.targets {
                    let Expr::Name(target) = target else { continue };
                    match target.id.as_str() {
                        "_name" => name = string_items(&assign.value).into_iter().next(),
                        "_inherit" => inherit = string_items(&assign.value),
                        "_inherits" => {
                            if let Expr::Dict(d) = &*assign.value {
                                inherits = d
                                    .items
                                    .iter()
                                    .filter_map(|i| i.key.as_ref())
                                    .flat_map(string_items)
                                    .collect();
                            }
                        }
                        _ => {}
                    }
                    if !is_fields_call(&assign.value) {
                        attributes.insert(target.id.to_string());
                    }
                }
            }
            let Some(model) = name.or_else(|| inherit.first().cloned()) else {
                continue;
            };
            let model = model.replace('.', "_");
            let facts = out.entry(model.clone()).or_default();
            facts.attributes.extend(attributes);
            for b in inherit.iter().map(|b| b.replace('.', "_")) {
                if b != model && !facts.inherit.contains(&b) {
                    facts.inherit.push(b);
                }
            }
            facts
                .inherits
                .extend(inherits.iter().map(|b| b.replace('.', "_")));
        }
        Ok(out)
    }

    fn sha256(bytes: &[u8]) -> String {
        format!("{:x}", Sha256::digest(bytes))
    }

    fn addon_root(src: &Path, addon: &str) -> Option<PathBuf> {
        [format!("addons/{addon}"), format!("odoo/addons/{addon}")]
            .into_iter()
            .map(PathBuf::from)
            .find(|rel| src.join(rel).join("__manifest__.py").is_file())
    }

    /// The addon's dependency closure from `__manifest__.py` `depends`.
    fn dependency_closure(
        src: &Path,
        addon: &str,
    ) -> Result<BTreeMap<String, (PathBuf, Vec<String>)>, String> {
        let mut seen = BTreeMap::new();
        let mut todo = vec![addon.to_string()];
        while let Some(a) = todo.pop() {
            if seen.contains_key(&a) {
                continue;
            }
            let root = addon_root(src, &a).ok_or_else(|| format!("no manifest for addon {a}"))?;
            let manifest = std::fs::read_to_string(src.join(&root).join("__manifest__.py"))
                .map_err(|e| format!("{a}: {e}"))?;
            let parsed = parse_module(&manifest).map_err(|e| format!("{a}: {e}"))?;
            let mut depends = Vec::new();
            for stmt in &parsed.syntax().body {
                let Stmt::Expr(e) = stmt else { continue };
                if let Expr::Dict(d) = &*e.value {
                    for item in &d.items {
                        if item
                            .key
                            .as_ref()
                            .is_some_and(|k| string_items(k) == ["depends"])
                        {
                            depends.extend(string_items(&item.value));
                        }
                    }
                }
            }
            todo.extend(depends.iter().cloned());
            seen.insert(a, (root, depends));
        }
        Ok(seen)
    }

    /// Each addon's depth in the dependency graph ([`super::ClosureFile::load_rank`]).
    fn load_ranks(addons: &BTreeMap<String, (PathBuf, Vec<String>)>) -> BTreeMap<String, u32> {
        fn rank(
            a: &str,
            addons: &BTreeMap<String, (PathBuf, Vec<String>)>,
            memo: &mut BTreeMap<String, u32>,
        ) -> u32 {
            if let Some(&r) = memo.get(a) {
                return r;
            }
            // A cycle cannot occur in a loadable manifest graph; the entry
            // guards the recursion all the same.
            memo.insert(a.to_string(), 0);
            let r = addons.get(a).map_or(0, |(_, deps)| {
                deps.iter()
                    .map(|d| rank(d, addons, memo) + 1)
                    .max()
                    .unwrap_or(0)
            });
            memo.insert(a.to_string(), r);
            r
        }
        let mut memo = BTreeMap::new();
        for a in addons.keys() {
            rank(a, addons, &mut memo);
        }
        memo
    }

    fn python_files(src: &Path, root: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
        let mut entries: Vec<_> = std::fs::read_dir(src.join(root))
            .map_err(|e| format!("{}: {e}", root.display()))?
            .filter_map(Result::ok)
            .collect();
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries {
            let rel = root.join(entry.file_name());
            let name = entry.file_name().to_string_lossy().to_string();
            if entry.path().is_dir() {
                if !SKIPPED_DIRS.contains(&name.as_str()) {
                    python_files(src, &rel, out)?;
                }
            } else if rel.extension().is_some_and(|e| e == "py") && name != "__manifest__.py" {
                out.push(rel);
            }
        }
        Ok(())
    }

    /// The members of `class_names` in a module, by the rules of
    /// [`Framework::members`].
    fn framework_members(source: &str, class_names: &[&str]) -> Result<Vec<String>, String> {
        let parsed = parse_module(source).map_err(|e| e.to_string())?;
        let mut members = BTreeSet::new();
        for stmt in &parsed.syntax().body {
            let Stmt::ClassDef(class) = stmt else {
                continue;
            };
            if !class_names.contains(&class.name.as_str()) {
                continue;
            }
            for s in &class.body {
                match s {
                    Stmt::FunctionDef(f) => {
                        members.insert(f.name.to_string());
                    }
                    Stmt::Assign(a) => {
                        for t in &a.targets {
                            if let Expr::Name(n) = t {
                                if n.id.as_str() == "__slots__" {
                                    members.extend(string_items(&a.value));
                                }
                                members.insert(n.id.to_string());
                            }
                        }
                    }
                    Stmt::AnnAssign(a) => {
                        if let Expr::Name(n) = &*a.target {
                            members.insert(n.id.to_string());
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(members.into_iter().collect())
    }

    struct Scanned {
        path: String,
        addon: String,
        bytes: Vec<u8>,
        /// model → (fields, methods) from ruff, and the class-body facts.
        models: BTreeMap<String, (Vec<String>, Vec<String>, ClassFacts)>,
    }

    fn scan(src: &Path, addon: &str, rel: &Path) -> Result<Scanned, String> {
        let bytes = std::fs::read(src.join(rel)).map_err(|e| format!("{}: {e}", rel.display()))?;
        let text = String::from_utf8_lossy(&bytes).to_string();
        let graph = ruff_python_spo::extract_from_source(&text);
        let mut facts = class_facts(&text).unwrap_or_default();
        let mut models = BTreeMap::new();
        for m in &graph.models {
            let mut fields: Vec<String> = m.fields.iter().map(|f| f.name.clone()).collect();
            let mut methods: Vec<String> = m
                .functions
                .iter()
                .chain(m.helpers.iter())
                .map(|f| f.name.clone())
                .collect();
            fields.sort();
            fields.dedup();
            methods.sort();
            methods.dedup();
            let class = facts.remove(&m.name).unwrap_or_default();
            models.insert(m.name.clone(), (fields, methods, class));
        }
        // A class ruff does not turn into a model (no fields, no methods) can
        // still declare attributes or bases.
        for (name, class) in facts {
            models.insert(name, (Vec::new(), Vec::new(), class));
        }
        Ok(Scanned {
            path: rel.to_string_lossy().to_string(),
            addon: addon.to_string(),
            bytes,
            models,
        })
    }

    /// Harvests the closure of `model`, declared in `model_file` of `addon`,
    /// from the Odoo checkout at `src`.
    ///
    /// # Errors
    ///
    /// When a manifest of the dependency closure, the model file or
    /// `odoo/orm/models.py` is missing or does not parse.
    #[allow(clippy::too_many_lines)]
    pub fn harvest(
        src: &Path,
        addon: &str,
        model_file: &str,
        model: &str,
        source_commit: &str,
        ruff_rev: &str,
    ) -> Result<Closure, String> {
        let addons = dependency_closure(src, addon)?;
        let ranks = load_ranks(&addons);
        let mut scanned = Vec::new();
        for (name, (root, _)) in &addons {
            let mut files = Vec::new();
            python_files(src, root, &mut files)?;
            for rel in files {
                if rel.to_string_lossy() != model_file {
                    scanned.push(scan(src, name, &rel)?);
                }
            }
        }
        let primary_text = std::fs::read_to_string(src.join(model_file))
            .map_err(|e| format!("{model_file}: {e}"))?;
        let primary_facts = class_facts(&primary_text)?
            .remove(model)
            .ok_or_else(|| format!("{model_file} declares no class of {model}"))?;

        // Bases, breadth first from the model: the fewest edges to each, and
        // whether some path to it uses `_inherit` edges only (then its methods
        // are inherited; a path through `_inherits` lends fields only). The
        // model's extensions name parents of the model itself.
        let parents_of = |name: &str| {
            let mut inherit = BTreeSet::new();
            let mut inherits = BTreeSet::new();
            if name == model {
                inherit.extend(primary_facts.inherit.iter().cloned());
                inherits.extend(primary_facts.inherits.iter().cloned());
            }
            for s in &scanned {
                if let Some((_, _, class)) = s.models.get(name) {
                    inherit.extend(class.inherit.iter().cloned());
                    inherits.extend(class.inherits.iter().cloned());
                }
            }
            (inherit, inherits)
        };
        let mut reach: BTreeMap<String, (u32, bool)> = BTreeMap::new();
        let mut queue = std::collections::VecDeque::from([(model.to_string(), 0u32, true)]);
        while let Some((name, hops, methods)) = queue.pop_front() {
            let (inherit, inherits) = parents_of(&name);
            let edges = inherit
                .into_iter()
                .map(|p| (p, methods))
                .chain(inherits.into_iter().map(|p| (p, false)));
            for (parent, methods) in edges {
                if parent == model {
                    continue;
                }
                let improved = match reach.get(&parent) {
                    None => true,
                    Some(&(h, m)) => hops + 1 < h || (methods && !m),
                };
                if improved {
                    let entry = reach.entry(parent.clone()).or_insert((hops + 1, methods));
                    entry.0 = entry.0.min(hops + 1);
                    entry.1 |= methods;
                    queue.push_back((parent, hops + 1, methods));
                }
            }
        }
        let role_of = |name: &str| {
            if name == model {
                Some((Role::ModelExtension, 0))
            } else if let Some(&(hops, methods)) = reach.get(name) {
                Some((
                    if methods {
                        Role::Base
                    } else {
                        Role::DelegatedBase
                    },
                    hops,
                ))
            } else if name == "base" {
                Some((Role::BaseExtension, 0))
            } else {
                None
            }
        };
        let mut files = Vec::new();
        for s in scanned {
            let mut models = Vec::new();
            for (name, (fields, methods, class)) in s.models {
                let Some((role, hops)) = role_of(&name) else {
                    continue;
                };
                models.push(ModelDecl {
                    model: name,
                    role,
                    hops,
                    fields,
                    methods,
                    attributes: class.attributes.into_iter().collect(),
                    inherit: class.inherit.into_iter().collect(),
                    inherits: class.inherits.into_iter().collect(),
                });
            }
            if !models.is_empty() {
                files.push(ClosureFile {
                    path: s.path,
                    load_rank: ranks.get(&s.addon).copied().unwrap_or(0),
                    addon: s.addon,
                    sha256: sha256(&s.bytes),
                    models,
                });
            }
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));

        let roots: BTreeMap<String, PathBuf> = addons
            .iter()
            .map(|(name, (root, _))| (name.clone(), root.clone()))
            .collect();
        let (mro, mro_refusals) = crate::effective_mro::effective_mro(src, &roots, &ranks, model)?;

        let framework_path = "odoo/orm/models.py";
        let framework_bytes = std::fs::read(src.join(framework_path))
            .map_err(|e| format!("{framework_path}: {e}"))?;
        let framework = Framework {
            path: framework_path.to_string(),
            sha256: sha256(&framework_bytes),
            members: framework_members(
                &String::from_utf8_lossy(&framework_bytes),
                &["BaseModel", "AbstractModel", "Model"],
            )?,
        };
        Ok(Closure {
            source_commit: source_commit.to_string(),
            ruff_rev: ruff_rev.to_string(),
            model: model.to_string(),
            model_file: model_file.to_string(),
            primary: ModelDecl {
                model: model.to_string(),
                role: Role::Model,
                fields: Vec::new(),
                methods: Vec::new(),
                attributes: primary_facts.attributes.iter().cloned().collect(),
                inherit: primary_facts.inherit.clone(),
                inherits: primary_facts.inherits.iter().cloned().collect(),
                hops: 0,
            },
            addons: addons.into_keys().collect(),
            files,
            framework,
            mro,
            mro_refusals,
        })
    }
}
