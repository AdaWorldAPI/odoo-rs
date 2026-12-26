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
