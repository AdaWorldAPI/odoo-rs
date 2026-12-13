//! The effective method resolution order of one Odoo model, from source.
//!
//! Odoo's precedence between two declarations of a member is Python's: the
//! C3 linearization of the model's registry class. That class is assembled at
//! load time, so its order is recovered here by replaying, from the source of
//! the pinned checkout, the three steps that build it:
//!
//! 1. **Module order.** In `load` mode `base` comes first (phase 0) and every
//!    other module follows, sorted by depth (the longest path to `base` along
//!    manifest `depends`) and then by name (`odoo/modules/module_graph.py`
//!    `ModuleNode.depth`, `ModuleGraph.__iter__`).
//! 2. **Definition order within a module.** A model class registers itself
//!    when Python creates it (`odoo/orm/models.py` `MetaModel.__init__`
//!    appends to `_module_to_models__`), so the order is Python import order
//!    from the addon's `__init__.py`. Imports are followed as Python executes
//!    them: top-level statements in order, each module once; an
//!    `if TYPE_CHECKING:` body never runs; any other top-level `if` that could
//!    register a model is refused, not guessed.
//! 3. **Composition.** `odoo/orm/model_classes.py` `add_to_registry`, applied
//!    to every definition in order: a definition's bases are
//!    `LastOrderedSet([definition, *parents])` with `base` appended, an
//!    extension (its `_name` among its `_inherit`) splicing in the model's
//!    previous bases (`odoo/tools/misc.py` `LastOrderedSet`: an element added
//!    again moves to the end). The registry class's bases are those
//!    (`_prepare_setup`), and the order is their C3 linearization.
//!
//! This is cold, source-backed evidence, not an Odoo registry: the installed
//! set is the declaring addon's dependency closure, in `load` mode. An addon
//! outside that closure that extends one of these models is not counted.
//! Python inheritance between definition classes other than through the
//! model classes is refused.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use ruff_python_ast::{Expr, Stmt};
use ruff_python_parser::parse_module;

use crate::closure::MroEntry;

/// The Python bases a model definition class may have.
const MODEL_BASES: [&str; 8] = [
    "models.Model",
    "models.AbstractModel",
    "models.TransientModel",
    "models.BaseModel",
    "Model",
    "AbstractModel",
    "TransientModel",
    "BaseModel",
];

/// One registered model definition class.
struct Definition {
    path: String,
    /// The class's index among the registered definitions of its file.
    class: u32,
    /// `_name`, dotted as written.
    name: String,
    /// `_inherit`, in source order.
    inherit: Vec<String>,
}

fn dotted(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Name(n) => Some(n.id.to_string()),
        Expr::Attribute(a) => Some(format!("{}.{}", dotted(&a.value)?, a.attr.id)),
        _ => None,
    }
}

fn strings(expr: &Expr) -> Vec<String> {
    match expr {
        Expr::StringLiteral(s) => vec![s.value.to_str().to_string()],
        Expr::List(l) => l.elts.iter().flat_map(strings).collect(),
        Expr::Tuple(t) => t.elts.iter().flat_map(strings).collect(),
        _ => Vec::new(),
    }
}

/// Replays an addon's imports in Python's order, recording model classes.
struct Loader<'a> {
    src: &'a Path,
    roots: &'a BTreeMap<String, PathBuf>,
    done: BTreeSet<String>,
    defs: Vec<(String, Definition)>,
    refusals: Vec<String>,
}

impl Loader<'_> {
    /// The file a dotted `odoo.addons.<addon>.…` module is executed from.
    fn module_file(&self, module: &str) -> Option<PathBuf> {
        let parts: Vec<&str> = module.split('.').collect();
        if parts.len() < 3 || parts[0] != "odoo" || parts[1] != "addons" {
            return None;
        }
        let mut base = self.roots.get(parts[2])?.clone();
        for p in &parts[3..] {
            base.push(p);
        }
        let package = base.join("__init__.py");
        if self.src.join(&package).is_file() {
            return Some(package);
        }
        let file = base.with_extension("py");
        self.src.join(&file).is_file().then_some(file)
    }

    fn run(&mut self, module: &str) -> Result<(), String> {
        if !self.done.insert(module.to_string()) {
            return Ok(());
        }
        let Some(path) = self.module_file(module) else {
            return Ok(());
        };
        let package = if path.ends_with("__init__.py") {
            module.to_string()
        } else {
            module
                .rsplit_once('.')
                .map_or(module, |(p, _)| p)
                .to_string()
        };
        let addon = module.split('.').nth(2).unwrap_or_default().to_string();
        let rel = path.to_string_lossy().to_string();
        let text =
            std::fs::read_to_string(self.src.join(&path)).map_err(|e| format!("{rel}: {e}"))?;
        let parsed = parse_module(&text).map_err(|e| format!("{rel}: {e}"))?;
        let mut stmts = Vec::new();
        self.flatten(parsed.syntax().body.iter(), &rel, &mut stmts);
        let mut index = 0u32;
        for stmt in stmts {
            match stmt {
                Stmt::ImportFrom(i) => {
                    let target = if i.level > 0 {
                        let mut base: Vec<&str> = package.split('.').collect();
                        for _ in 1..i.level {
                            base.pop();
                        }
                        let mut t = base.join(".");
                        if let Some(m) = &i.module {
                            t = format!("{t}.{m}");
                        }
                        t
                    } else {
                        i.module
                            .as_ref()
                            .map_or_else(String::new, ToString::to_string)
                    };
                    if !target.starts_with("odoo.addons.") {
                        continue;
                    }
                    self.run(&target)?;
                    for alias in &i.names {
                        // `from . import x` executes submodule `x` when it exists.
                        self.run(&format!("{target}.{}", alias.name))?;
                    }
                }
                Stmt::Import(i) => {
                    for alias in &i.names {
                        let name = alias.name.to_string();
                        if name.starts_with("odoo.addons.") {
                            let parts: Vec<&str> = name.split('.').collect();
                            for n in 3..=parts.len() {
                                self.run(&parts[..n].join("."))?;
                            }
                        }
                    }
                }
                Stmt::ClassDef(class) => {
                    if let Some(def) = self.definition(class, &rel, index) {
                        self.defs.push((addon.clone(), def));
                        index += 1;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Top-level statements in execution order.
    fn flatten<'s>(
        &mut self,
        body: impl Iterator<Item = &'s Stmt>,
        rel: &str,
        out: &mut Vec<&'s Stmt>,
    ) {
        for stmt in body {
            match stmt {
                Stmt::Try(t) => self.flatten(t.body.iter(), rel, out),
                Stmt::If(i) => {
                    let checking = dotted(&i.test)
                        .is_some_and(|t| t == "TYPE_CHECKING" || t == "typing.TYPE_CHECKING");
                    let plain_else = i.elif_else_clauses.len() <= 1
                        && i.elif_else_clauses.iter().all(|c| c.test.is_none());
                    if checking && plain_else {
                        for clause in &i.elif_else_clauses {
                            self.flatten(clause.body.iter(), rel, out);
                        }
                    } else if loads_models(stmt) {
                        self.refusals.push(format!(
                            "{rel}: a conditional import or model class at top level"
                        ));
                    }
                }
                _ => out.push(stmt),
            }
        }
    }

    fn definition(
        &mut self,
        class: &ruff_python_ast::StmtClassDef,
        rel: &str,
        index: u32,
    ) -> Option<Definition> {
        let mut name = None;
        let mut inherit: Option<(Vec<String>, bool)> = None;
        let mut register = true;
        for s in &class.body {
            let Stmt::Assign(a) = s else { continue };
            for t in &a.targets {
                let Expr::Name(t) = t else { continue };
                match t.id.as_str() {
                    "_name" => name = strings(&a.value).into_iter().next(),
                    "_inherit" => {
                        inherit = Some((
                            strings(&a.value),
                            matches!(*a.value, Expr::StringLiteral(_)),
                        ));
                    }
                    "_register" => {
                        if let Expr::BooleanLiteral(b) = &*a.value {
                            register = b.value;
                        }
                    }
                    _ => {}
                }
            }
        }
        if !register || (name.is_none() && inherit.is_none()) {
            return None;
        }
        let bases: Vec<Option<String>> = class.bases().iter().map(dotted).collect();
        if !bases
            .iter()
            .all(|b| b.as_deref().is_some_and(|b| MODEL_BASES.contains(&b)))
        {
            self.refusals.push(format!(
                "{rel}: class {} has Python bases other than the model classes",
                class.name
            ));
        }
        let (inherit, inherit_is_str) = inherit.unwrap_or_default();
        let name = match name {
            Some(n) => n,
            // `MetaModel`: `_inherit = 'x'` sets `_name = 'x'`.
            None if inherit_is_str => inherit[0].clone(),
            None => {
                // `MetaModel` derives the name from the class name: not followed.
                self.refusals.push(format!(
                    "{rel}: class {} has an `_inherit` list and no `_name`",
                    class.name
                ));
                return None;
            }
        };
        Some(Definition {
            path: rel.to_string(),
            class: index,
            name,
            inherit,
        })
    }
}

/// Whether a statement can register a model: an addon import, or a class
/// assigning `_name` or `_inherit`, anywhere inside it.
fn loads_models(stmt: &Stmt) -> bool {
    match stmt {
        Stmt::ImportFrom(i) => {
            i.level > 0 || i.module.as_ref().is_some_and(|m| m.starts_with("odoo.addons."))
        }
        Stmt::Import(i) => i.names.iter().any(|a| a.name.starts_with("odoo.addons.")),
        Stmt::ClassDef(c) => c.body.iter().any(|s| {
            matches!(s, Stmt::Assign(a) if a.targets.iter().any(|t|
                matches!(t, Expr::Name(n) if n.id.as_str() == "_name" || n.id.as_str() == "_inherit")))
        }),
        Stmt::If(i) => {
            i.body.iter().any(loads_models)
                || i.elif_else_clauses.iter().any(|c| c.body.iter().any(loads_models))
        }
        Stmt::Try(t) => {
            t.body.iter().any(loads_models)
                || t.orelse.iter().any(loads_models)
                || t.finalbody.iter().any(loads_models)
        }
        _ => false,
    }
}

/// The `load`-mode module order: `base`, then by depth, then by name.
#[must_use]
pub fn module_order(depth: &BTreeMap<String, u32>) -> Vec<String> {
    let mut order: Vec<&String> = depth.keys().collect();
    order.sort_by_key(|a| (u8::from(a.as_str() != "base"), depth[*a], (*a).clone()));
    order.into_iter().cloned().collect()
}

/// C3 linearization of `node` over `bases`, most specific first; `None`
/// when the hierarchy admits no consistent order.
fn linearize(
    node: usize,
    bases: &[Vec<usize>],
    memo: &mut HashMap<usize, Option<Vec<usize>>>,
) -> Option<Vec<usize>> {
    if let Some(l) = memo.get(&node) {
        return l.clone();
    }
    memo.insert(node, None); // a cycle reads as no order
    let mut seqs: Vec<Vec<usize>> = Vec::new();
    for &b in &bases[node] {
        seqs.push(linearize(b, bases, memo)?);
    }
    seqs.push(bases[node].clone());
    let mut out = vec![node];
    loop {
        seqs.retain(|s| !s.is_empty());
        if seqs.is_empty() {
            break;
        }
        let head = seqs
            .iter()
            .map(|s| s[0])
            .find(|h| seqs.iter().all(|s| !s[1..].contains(h)))?;
        out.push(head);
        for s in &mut seqs {
            if s[0] == head {
                s.remove(0);
            }
        }
    }
    memo.insert(node, Some(out.clone()));
    Some(out)
}

/// The effective MRO of `model` (underscore-normalised) over its
/// definition classes, most specific first, and the reasons it could not be
/// derived when it is empty. `roots` maps each installed addon to its path
/// in the checkout and `depth` to its manifest depth.
///
/// # Errors
///
/// When a source file cannot be read or does not parse.
#[allow(clippy::too_many_lines)]
pub fn effective_mro(
    src: &Path,
    roots: &BTreeMap<String, PathBuf>,
    depth: &BTreeMap<String, u32>,
    model: &str,
) -> Result<(Vec<MroEntry>, Vec<String>), String> {
    let order = module_order(depth);
    let mut loader = Loader {
        src,
        roots,
        done: BTreeSet::new(),
        defs: Vec::new(),
        refusals: Vec::new(),
    };
    for addon in &order {
        loader.run(&format!("odoo.addons.{addon}"))?;
    }
    let Loader {
        defs, mut refusals, ..
    } = loader;
    let mut by_addon: BTreeMap<&str, Vec<&Definition>> = BTreeMap::new();
    for (addon, d) in &defs {
        by_addon.entry(addon.as_str()).or_default().push(d);
    }

    // Nodes: 0 is the framework (`BaseModel` and its subclasses); then one
    // per definition class, and one per registry class.
    let mut bases: Vec<Vec<usize>> = vec![Vec::new()];
    let mut entry_of: HashMap<usize, MroEntry> = HashMap::new();
    let mut registry: BTreeMap<String, usize> = BTreeMap::new();
    let mut base_classes: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for addon in &order {
        for d in by_addon.get(addon.as_str()).into_iter().flatten() {
            let def_node = bases.len();
            bases.push(vec![0]);
            entry_of.insert(
                def_node,
                MroEntry {
                    path: d.path.clone(),
                    model: d.name.replace('.', "_"),
                    class: d.class,
                },
            );
            let mut parents = d.inherit.clone();
            if d.name != "base" {
                parents.push("base".into());
            }
            if parents.contains(&d.name) && !registry.contains_key(&d.name) {
                refusals.push(format!(
                    "{}: extends {} before it is defined",
                    d.path, d.name
                ));
                continue;
            }
            if !registry.contains_key(&d.name) {
                registry.insert(d.name.clone(), bases.len());
                bases.push(Vec::new());
            }
            // LastOrderedSet([definition, …]): a repeated element moves to the end.
            let mut set: Vec<usize> = vec![def_node];
            let add = |set: &mut Vec<usize>, n: usize| {
                set.retain(|&x| x != n);
                set.push(n);
            };
            let mut complete = true;
            for p in &parents {
                if p == &d.name {
                    for &b in base_classes.get(p).into_iter().flatten() {
                        add(&mut set, b);
                    }
                } else if let Some(&r) = registry.get(p) {
                    add(&mut set, r);
                } else {
                    refusals.push(format!(
                        "{}: parent {p} of {} is not installed",
                        d.path, d.name
                    ));
                    complete = false;
                }
            }
            if complete {
                base_classes.insert(d.name.clone(), set);
            }
        }
    }
    for (name, node) in &registry {
        if let Some(b) = base_classes.get(name) {
            bases[*node].clone_from(b);
        }
    }
    // `model` is underscore-normalised, as the closure names models.
    let target = registry
        .iter()
        .find(|(name, _)| name.replace('.', "_") == model)
        .map(|(_, &n)| n);
    let Some(target) = target else {
        refusals.push(format!("{model} is not in the registry"));
        return Ok((Vec::new(), refusals));
    };
    let mut memo = HashMap::new();
    let Some(l) = linearize(target, &bases, &mut memo) else {
        refusals.push(format!("{model} has no consistent C3 linearization"));
        return Ok((Vec::new(), refusals));
    };
    let mro: Vec<MroEntry> = l.iter().filter_map(|n| entry_of.get(n).cloned()).collect();
    let mut seen = BTreeSet::new();
    if let Some(e) = mro
        .iter()
        .find(|e| !seen.insert((e.path.clone(), e.model.clone())))
    {
        refusals.push(format!(
            "{} declares {} in more than one class",
            e.path, e.model
        ));
    }
    if refusals.is_empty() {
        Ok((mro, refusals))
    } else {
        Ok((Vec::new(), refusals))
    }
}
