//! One codebook page as the class view every consumer reads positions through.
//!
//! A `WideFieldMask` carries no basis: bit `c` means "the field at position
//! `c` of whatever view the receiver holds". DT64 gives a field the position
//! of its index in [`ClassView::fields`]; the kiosk and RBAC give it its
//! codebook code. Unless both read the same list, one class has two position
//! spaces in one type, and intersecting a method's reads with a role's grant
//! answers wrongly without any error.
//!
//! [`CodebookPage`] is that one list: `fields(class)[c]` is the field at code
//! `c` of the page. A code whose name the field census does not admit (a
//! relation path, a method or an ORM name the harvest observed, G1c) keeps
//! its index with a placeholder no field name can equal, so nothing binds to
//! it and no later code moves. A field on another page is not in this view at
//! all; a read of it is refused by DT64 as an unknown field, never silently
//! rebound. It is in the view of its own graph ([`ACCOUNT_MOVE_GRAPHS`]).

use std::collections::BTreeMap;

use lance_graph_contract::class_view::{ClassId, ClassView, WideFieldMask};
use lance_graph_contract::ontology::{DisplayTemplate, FieldRef};

use crate::codebook::Codebook;
use crate::field_census::{FieldFacts, Standing};

/// The graphs `account.move`'s fields live in: each codebook page with the
/// classid (left half) it is read, granted and bound under. A classid is one
/// graph and a mask addresses 256 positions of it, so the model's second page
/// is OGAR's `commercial_document_ext`, a graph of its own, not a second page
/// under `commercial_document`.
pub const ACCOUNT_MOVE_GRAPHS: &[(&str, ClassId)] = &[
    (
        "account_move.field",
        ogar_vocab::class_ids::COMMERCIAL_DOCUMENT,
    ),
    (
        "account_move.field#2",
        ogar_vocab::class_ids::COMMERCIAL_DOCUMENT_EXT,
    ),
];

/// Fields placed on a page: `(code, name)`, in the order they were given.
pub type Placed = Vec<(u8, String)>;

/// The class view of one codebook page.
#[derive(Debug, Clone)]
pub struct CodebookPage {
    class: ClassId,
    page: String,
    model: String,
    fields: Vec<FieldRef>,
}

impl CodebookPage {
    /// The view of `page` for `class`. `model` is the corpus prefix
    /// (`odoo:account_move`); `facts` is the field census, which decides
    /// which positioned names are fields.
    #[must_use]
    pub fn new(
        cb: &Codebook,
        facts: &BTreeMap<String, FieldFacts>,
        model: &str,
        class: ClassId,
        page: &str,
    ) -> Self {
        let prefix = format!("{model}.");
        let fields = cb
            .page(page)
            .map(|(code, name)| {
                let member = name.strip_prefix(&prefix).filter(|m| !m.contains('.'));
                match member {
                    Some(m)
                        if facts
                            .get(m)
                            .is_some_and(|f| f.standing() == Standing::Admitted) =>
                    {
                        FieldRef::new(name, m)
                    }
                    _ => FieldRef::new(String::new(), placeholder(code)),
                }
            })
            .collect();
        CodebookPage {
            class,
            page: page.to_owned(),
            model: model.to_owned(),
            fields,
        }
    }

    /// The codebook group this view reads.
    #[must_use]
    pub fn page(&self) -> &str {
        &self.page
    }

    /// The code of field `name` on this page, if it is an admitted field here.
    #[must_use]
    pub fn code_of(&self, name: &str) -> Option<u8> {
        self.fields
            .iter()
            .position(|f| f.label == name)
            .and_then(|p| u8::try_from(p).ok())
    }

    /// The names of `names` that are admitted fields on this page, with their
    /// codes, in the order given.
    #[must_use]
    pub fn place(&self, names: &[String]) -> Placed {
        names
            .iter()
            .filter_map(|n| self.code_of(n).map(|c| (c, n.clone())))
            .collect()
    }

    /// Splits `placed` (from [`CodebookPage::place`]) into the fields
    /// `visible` shows and the ones it hides, both in the order given.
    /// `visible` must be a mask over this page: its bit `c` is read as the
    /// field at code `c` here.
    #[must_use]
    pub fn split_visible(&self, placed: Placed, visible: &WideFieldMask) -> (Placed, Placed) {
        placed.into_iter().partition(|(c, _)| visible.has(*c))
    }

    /// The corpus predicate of field `name` (`odoo:account_move.name`).
    #[must_use]
    pub fn predicate(&self, name: &str) -> String {
        format!("{}.{name}", self.model)
    }
}

/// A model's graphs as one consumer view, with a declared reading for each
/// behaviour that names fields of more than one graph.
///
/// A behaviour is bound against the field basis of its own classid
/// (`ClassView::lens_fields`). For most methods that is the basis of the graph
/// they apply on. A method that names fields of two graphs reads one record
/// through two classids; no single graph's basis holds all its fields. The
/// intake declares its reading instead: exactly the fields it names, in
/// `(graph, code)` order, so the reading does not move when either codebook
/// page grows.
#[derive(Debug, Clone)]
pub struct GraphReadings {
    pages: Vec<CodebookPage>,
    readings: BTreeMap<u32, Vec<FieldRef>>,
}

impl GraphReadings {
    /// The view over `pages`, in graph order, with no reading declared.
    #[must_use]
    pub fn new(pages: Vec<CodebookPage>) -> Self {
        GraphReadings {
            pages,
            readings: BTreeMap::new(),
        }
    }

    /// Where `name` sits: `(graph index, code)`, if it is an admitted field
    /// of one of the graphs.
    #[must_use]
    pub fn place_of(&self, name: &str) -> Option<(usize, u8)> {
        self.pages
            .iter()
            .enumerate()
            .find_map(|(g, p)| p.code_of(name).map(|c| (g, c)))
    }

    /// Declares the reading of `behaviour` (`class :: 0xF###`) as the fields
    /// `names`, if they are all admitted fields and sit on more than one
    /// graph. Returns whether a reading was declared: a behaviour whose fields
    /// are all on one graph keeps that graph's basis, and one that names
    /// anything else (a relation path, a method) is left to be refused on it.
    pub fn declare(&mut self, behaviour: u32, names: &[String]) -> bool {
        self.declare_with(behaviour, names, |_| None)
    }

    /// [`declare`](Self::declare), with `related` answering for a name that
    /// is not a field of the model's graphs: the field a declared relation
    /// path lands on, or `None`. A reading is declared when every name is
    /// placed and the names leave one graph: by spanning two, or by going
    /// through a relation. Own fields come first in `(graph, code)` order,
    /// then relation paths in path order.
    pub fn declare_with(
        &mut self,
        behaviour: u32,
        names: &[String],
        related: impl Fn(&str) -> Option<FieldRef>,
    ) -> bool {
        let mut placed: Vec<(usize, u8)> = Vec::with_capacity(names.len());
        let mut paths: BTreeMap<String, FieldRef> = BTreeMap::new();
        for n in names {
            if let Some(at) = self.place_of(n) {
                placed.push(at);
            } else if let Some(field) = related(n) {
                paths.insert(n.clone(), field);
            } else {
                return false;
            }
        }
        placed.sort_unstable();
        placed.dedup();
        let spans = placed.first().map(|a| a.0) != placed.last().map(|a| a.0);
        if !spans && paths.is_empty() {
            return false;
        }
        let reading = placed
            .into_iter()
            .map(|(g, c)| self.pages[g].fields[usize::from(c)].clone())
            .chain(paths.into_values())
            .collect();
        self.readings.insert(behaviour, reading);
        true
    }

    /// Declares the reading of `behaviour` for a behaviour registered on one
    /// left side whatever graphs its fields sit on.
    ///
    /// With `home = Some(g)` the behaviour sits on graph `g`: it keeps that
    /// graph's basis when every name is a field of it, and gets a reading
    /// when any name is a field of another graph or a relation path. With
    /// `home = None` the behaviour sits on a seat, a left side with no fields
    /// of its own, and always gets a reading (an empty one if it names
    /// nothing). Returns whether a reading was declared; `false` also when a
    /// name is not placed, and the behaviour is then left to be refused on it.
    pub fn declare_for(
        &mut self,
        behaviour: u32,
        names: &[String],
        home: Option<usize>,
        related: impl Fn(&str) -> Option<FieldRef>,
    ) -> bool {
        let mut placed: Vec<(usize, u8)> = Vec::with_capacity(names.len());
        let mut paths: BTreeMap<String, FieldRef> = BTreeMap::new();
        for n in names {
            if let Some(at) = self.place_of(n) {
                placed.push(at);
            } else if let Some(field) = related(n) {
                paths.insert(n.clone(), field);
            } else {
                return false;
            }
        }
        placed.sort_unstable();
        placed.dedup();
        let at_home = home.is_some_and(|g| paths.is_empty() && placed.iter().all(|a| a.0 == g));
        if at_home {
            return false;
        }
        let reading = placed
            .into_iter()
            .map(|(g, c)| self.pages[g].fields[usize::from(c)].clone())
            .chain(paths.into_values())
            .collect();
        self.readings.insert(behaviour, reading);
        true
    }

    /// The declared reading of `behaviour`, if any.
    #[must_use]
    pub fn reading(&self, behaviour: u32) -> Option<&[FieldRef]> {
        self.readings.get(&behaviour).map(Vec::as_slice)
    }

    fn page_of(&self, class: ClassId) -> Option<&CodebookPage> {
        self.pages.iter().find(|p| p.class == class)
    }
}

/// The relations a harvest declares, each with its comodel: the `target`
/// triples of field decorators (`fields.One2many('account.move.line', ...)`).
/// A relation path is looked up here; it is never inferred from the shape of
/// a name.
#[derive(Debug, Clone, Default)]
pub struct DeclaredRelations {
    comodels: BTreeMap<(String, String), String>,
    /// `<model>.<field>` names a harvest declares as fields (`has_field`).
    fields: std::collections::BTreeSet<String>,
    /// `<model>.<method>` names a harvest declares as methods (`has_function`).
    methods: std::collections::BTreeSet<String>,
    /// The models a model inherits from, most specific first.
    bases: BTreeMap<String, Vec<String>>,
    /// Methods every model has from the ORM (`BaseModel` and its subclasses).
    framework_methods: std::collections::BTreeSet<String>,
}

impl DeclaredRelations {
    /// The relations in `triples`: every `<model>.<field> target <comodel>`.
    #[must_use]
    pub fn from_triples<'a>(triples: impl IntoIterator<Item = &'a crate::Triple>) -> Self {
        let mut comodels = BTreeMap::new();
        let mut fields = std::collections::BTreeSet::new();
        let mut methods = std::collections::BTreeSet::new();
        for t in triples {
            match t.p.as_str() {
                "has_field" => {
                    fields.insert(t.o.clone());
                }
                "has_function" => {
                    methods.insert(t.o.clone());
                }
                _ => {}
            }
            if t.p != "target" {
                continue;
            }
            let Some((model, field)) = t.s.rsplit_once('.') else {
                continue;
            };
            let comodel = format!("odoo:{}", t.o.replace('.', "_"));
            comodels.insert((model.to_owned(), field.to_owned()), comodel);
        }
        DeclaredRelations {
            comodels,
            fields,
            methods,
            bases: BTreeMap::new(),
            framework_methods: std::collections::BTreeSet::new(),
        }
    }

    /// Declares the models `model` inherits from (as the corpus spells them),
    /// so a relation it has from a mixin is found on the mixin.
    #[must_use]
    pub fn with_bases(mut self, model: &str, bases: Vec<String>) -> Self {
        self.bases.insert(model.to_owned(), bases);
        self
    }

    /// Declares the methods every model has from the ORM, so a call of one
    /// through a relation (`line_ids._get_records_action`) is known as a call.
    #[must_use]
    pub fn with_framework_methods(mut self, members: impl IntoIterator<Item = String>) -> Self {
        self.framework_methods.extend(members);
        self
    }

    /// The comodel of relation `field` on `model` (both as the corpus spells
    /// them, `odoo:account_move`), if the harvest declares one on the model or
    /// on a model it inherits from.
    #[must_use]
    pub fn comodel(&self, model: &str, field: &str) -> Option<&str> {
        let own = self.comodels.get(&(model.to_owned(), field.to_owned()));
        own.or_else(|| {
            self.bases
                .get(model)?
                .iter()
                .find_map(|base| self.comodels.get(&(base.clone(), field.to_owned())))
        })
        .map(String::as_str)
    }

    /// The field `path` lands on, starting at `model`: every segment but the
    /// last must be a declared relation, and the last must be positioned by
    /// the codebook as a field of the model it lands on and not as one of
    /// its methods. `None` for a path with one segment, an undeclared hop, a
    /// method, or a landing model the codebook has no field page for.
    ///
    /// A path that lands on the census model (`account.move`, for example
    /// `line_ids.move_id.<name>`) must be a field the census `facts` admit: a
    /// codebook position there can be a method or an ORM name the harvest
    /// observed. Other landing models have no field census yet, so for them
    /// "positioned as a field" is what the harvest observed, not an
    /// admission.
    #[must_use]
    pub fn field_at(
        &self,
        cb: &Codebook,
        facts: &BTreeMap<String, FieldFacts>,
        model: &str,
        path: &str,
    ) -> Option<FieldRef> {
        let mut segments: Vec<&str> = path.split('.').collect();
        let last = segments.pop()?;
        if segments.is_empty() {
            return None;
        }
        let mut at = model;
        for hop in segments {
            at = self.comodel(at, hop)?;
        }
        let name = format!("{at}.{last}");
        // A field the ORM adds to every model (`id`, `create_date`, ...) is a
        // field of the comodel whether or not the harvest saw it read.
        if crate::field_census::framework_fields().contains(last) {
            return Some(FieldRef::new(name, path));
        }
        if at == crate::field_census::MODEL
            && facts
                .get(last)
                .is_none_or(|f| f.standing() != Standing::Admitted)
        {
            return None;
        }
        // A declaration in the comodel's own harvest is the stronger
        // evidence; a codebook position is what a reader of it observed.
        if self.methods.contains(&name) {
            return None;
        }
        if self.fields.contains(&name) {
            return Some(FieldRef::new(name, path));
        }
        let table = at.strip_prefix("odoo:")?;
        let (group, _) = cb.code_of(&name)?;
        if group.split('#').next() != Some(&format!("{table}.field")) {
            return None;
        }
        Some(FieldRef::new(name, path))
    }

    /// Whether `path` ends in a method of the model it lands on: every
    /// segment but the last is a declared relation, and the codebook
    /// positions the last as a function of that model. Such a name is a call
    /// through a relation, not a field read.
    #[must_use]
    pub fn method_at(&self, cb: &Codebook, model: &str, path: &str) -> bool {
        let mut segments: Vec<&str> = path.split('.').collect();
        let Some(last) = segments.pop() else {
            return false;
        };
        if segments.is_empty() {
            return false;
        }
        let mut at = model;
        for hop in segments {
            match self.comodel(at, hop) {
                Some(next) => at = next,
                None => return false,
            }
        }
        if self.methods.contains(&format!("{at}.{last}")) {
            return true;
        }
        // An ORM member is a method unless it is one of the fields the ORM
        // gives every model (`id`, `create_date`, ...) or the comodel declares
        // a field of that name: the list of ORM members names both kinds.
        if self.framework_methods.contains(last)
            && !crate::field_census::framework_fields().contains(last)
            && !self.fields.contains(&format!("{at}.{last}"))
        {
            return true;
        }
        let Some(table) = at.strip_prefix("odoo:") else {
            return false;
        };
        cb.code_of(&format!("{at}.{last}"))
            .is_some_and(|(group, _)| group.split('#').next() == Some(&format!("{table}.fn")))
    }
}

impl ClassView for GraphReadings {
    fn fields(&self, class: ClassId) -> &[FieldRef] {
        self.page_of(class).map_or(&[], |p| p.fields.as_slice())
    }
    fn template(&self, _class: ClassId) -> DisplayTemplate {
        DisplayTemplate::Detail
    }
    fn dolce_category_id(&self, _class: ClassId) -> u8 {
        0
    }
    fn lens_fields(&self, lens: u32) -> Option<&[FieldRef]> {
        self.reading(lens)
    }
    fn fields_at(&self, class: ClassId, _schema_rev: u32) -> Option<&[FieldRef]> {
        self.page_of(class).map(|p| p.fields.as_slice())
    }
    fn lens_fields_at(&self, lens: u32, _schema_rev: u32) -> Option<&[FieldRef]> {
        self.reading(lens)
    }
}

/// The label of a code that is not a field. A field name never starts with
/// `#`, so no read can resolve to it.
fn placeholder(code: u8) -> String {
    format!("#{code}")
}

impl ClassView for CodebookPage {
    fn fields(&self, class: ClassId) -> &[FieldRef] {
        if class == self.class {
            &self.fields
        } else {
            &[]
        }
    }
    fn template(&self, _class: ClassId) -> DisplayTemplate {
        DisplayTemplate::Detail
    }
    fn dolce_category_id(&self, _class: ClassId) -> u8 {
        0
    }
    fn fields_at(&self, class: ClassId, _schema_rev: u32) -> Option<&[FieldRef]> {
        (class == self.class).then_some(self.fields.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_never_equal_a_field_name() {
        for code in 0..=u8::MAX {
            let p = placeholder(code);
            assert!(p.starts_with('#'));
            assert!(!p[1..].chars().any(char::is_alphabetic));
        }
    }
}
