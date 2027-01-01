//! What somebody who signed in may see: ogar-rbac answers for the class and its
//! fields, and Odoo afterwards for the records, by the user that a role reads as.

use std::collections::BTreeMap;

use lance_graph_contract::class_view::WideFieldMask;
use lance_graph_contract::ogar_codebook::{render_classid, AppPrefix};
use lance_graph_contract::property::PrefetchDepth;
use lance_graph_contract::rbac::{ActorId, ClassGrant, OpMask, Operation, RoleId};
use od_ontology::codebook::Codebook;
use od_ontology::codebook_page::{CodebookPage, ACCOUNT_MOVE_GRAPHS};
use od_ontology::field_census::{census, registered};
use od_ontology::{codebook_wide_mask, mint_codebook_mask};
use ogar_auth::user::AuthenticatedUser;
use ogar_rbac::{GrantSource, OgarRbac};
use ogar_vocab::ports::{OdooPort, PortSpec};

use crate::pages::MOVE;
use crate::settings::Role;

const CODEBOOK: &str = include_str!("../../../data/codebook.tsv");

/// The roles of these pages: to read moves, payments and contacts, and to press their
/// buttons as well. Who has them is the settings' to say.
const READER: RoleId = "odoo-web-reader";
const ACTOR: RoleId = "odoo-web-actor";

/// A model on these pages.
struct Board {
    model: &'static str,
    /// Its graphs, each a class of its own. Moves have two. The buttons stand on the first.
    graphs: Vec<(u16, CodebookPage, WideFieldMask)>,
}

struct Grants {
    of: String,
    roles: &'static [RoleId],
    reads: Vec<ClassGrant>,
    acts: Vec<ClassGrant>,
    masks: Vec<(u16, WideFieldMask)>,
}

impl GrantSource for &Grants {
    fn roles_of(&self, actor: ActorId<'_>) -> &[RoleId] {
        match actor == self.of {
            true => self.roles,
            false => &[],
        }
    }

    fn grants_of(&self, role: RoleId) -> &[ClassGrant] {
        match role {
            READER => &self.reads,
            ACTOR => &self.acts,
            _ => &[],
        }
    }

    fn field_mask_of(&self, role: RoleId, concept: u16) -> Option<WideFieldMask> {
        let mut masks = self.masks.iter().filter(|_| self.roles.contains(&role));
        masks.find_map(|(of, mask)| (*of == concept).then(|| mask.clone()))
    }
}

/// A field and where it stands: the class of its graph and the position there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    pub class: u16,
    pub position: u8,
    pub name: String,
}

pub struct Rights {
    roles: Vec<Role>,
    boards: Vec<Board>,
}

/// Payments and contacts have one graph each, with the class that OGAR has for the model.
fn graphs(model: &str) -> Result<Vec<(String, u16)>, String> {
    if model == MOVE {
        let all = ACCOUNT_MOVE_GRAPHS.iter();
        return Ok(all
            .map(|(page, class)| ((*page).to_owned(), *class))
            .collect());
    }
    let class = OdooPort::class_id(model).ok_or_else(|| format!("{model} has no class"))?;
    Ok(vec![(format!("{}.field", model.replace('.', "_")), class)])
}

impl Rights {
    /// Those with one of `roles` may read these fields of each model.
    ///
    /// # Errors
    ///
    /// When a field has no place in the codebook.
    pub fn new(roles: Vec<Role>, fields: &[(&'static str, Vec<String>)]) -> Result<Self, String> {
        let codebook = Codebook::from_tsv(CODEBOOK).map_err(|e| format!("the codebook: {e:?}"))?;
        let mut boards = Vec::new();
        for (model, fields) in fields {
            let facts = match *model {
                MOVE => census().fields,
                model => registered(model),
            };
            let prefix = format!("odoo:{}", model.replace('.', "_"));
            let mut left: Vec<&String> = fields.iter().collect();
            let mut of_model = Vec::new();
            for (page, class) in graphs(model)? {
                let view = CodebookPage::new(&codebook, &facts, &prefix, class, &page);
                let here: Vec<String> = view.place(fields).into_iter().map(|(_, f)| f).collect();
                left.retain(|field| !here.contains(field));
                let mask = mint_codebook_mask(&codebook, &facts, &prefix, &page, &here);
                let mask = codebook_wide_mask(&mask, &page);
                let mask = mask.map_err(|e| format!("{page}: {e:?}"))?;
                of_model.push((class, view, mask));
            }
            if !left.is_empty() {
                return Err(format!("no field of {model}: {left:?}"));
            }
            boards.push(Board {
                model,
                graphs: of_model,
            });
        }
        Ok(Self { roles, boards })
    }

    /// The first of the settings that somebody with these roles has.
    fn role_of<'a>(&self, held: impl IntoIterator<Item = &'a str> + Clone) -> Option<&Role> {
        let is_held = |role: &&Role| held.clone().into_iter().any(|held| role.is(held));
        self.roles.iter().find(is_held)
    }

    /// The user of Odoo that somebody with these roles is here.
    #[must_use]
    pub fn user_of<'a>(&self, held: impl IntoIterator<Item = &'a str> + Clone) -> Option<i32> {
        self.role_of(held).map(|role| role.user)
    }

    /// The users of Odoo that somebody reads as, each once.
    #[must_use]
    pub fn users(&self) -> Vec<i32> {
        let mut users: Vec<i32> = self.roles.iter().map(|role| role.user).collect();
        users.sort_unstable();
        users.dedup();
        users
    }

    /// Whether `who` may do `what` on `class`, and which fields of it are open.
    fn decide(
        &self,
        who: &AuthenticatedUser,
        class: u16,
        what: Operation<'_>,
    ) -> Option<WideFieldMask> {
        let role = self.role_of(who.user.roles.iter().map(String::as_str))?;
        let graphs = || self.boards.iter().flat_map(|board| &board.graphs);
        let acts = self.boards.iter().filter_map(|board| board.graphs.first());
        let grants = Grants {
            of: who.user.subject.clone(),
            roles: match role.acts {
                true => &[READER, ACTOR],
                false => &[READER],
            },
            reads: graphs()
                .map(|(class, ..)| ClassGrant::new(*class, OpMask::READ))
                .collect(),
            acts: acts
                .map(|(class, ..)| ClassGrant::new(*class, OpMask::ACT))
                .collect(),
            masks: graphs()
                .map(|(class, _, mask)| (*class, mask.clone()))
                .collect(),
        };
        let at = render_classid(AppPrefix::Odoo.prefix(), class);
        let said = OgarRbac::new(&grants).authorize_user(who, at, what);
        let allowed = said.decision.is_allowed();
        allowed.then(|| said.visible_fields())
    }

    fn graphs(&self, model: &str) -> impl Iterator<Item = &(u16, CodebookPage, WideFieldMask)> {
        let of = self.boards.iter().find(|board| board.model == model);
        of.into_iter().flat_map(|board| &board.graphs)
    }

    /// Whether a page has the way to `what`, and its address answers: on one graph
    /// of the model at least, as `visible` shows the fields of either.
    #[must_use]
    pub fn may(&self, who: &AuthenticatedUser, model: &str, what: Operation<'_>) -> bool {
        let mut graphs = self.graphs(model);
        graphs.any(|(class, ..)| self.decide(who, *class, what.clone()).is_some())
    }

    /// Of `fields` of the model those that `who` may see, in their order.
    #[must_use]
    pub fn visible(&self, who: &AuthenticatedUser, model: &str, fields: &[String]) -> Vec<Placed> {
        let mut seen = BTreeMap::new();
        for (class, view, _) in self.graphs(model) {
            let Some(mask) = self.decide(who, *class, READ) else {
                continue;
            };
            for (position, name) in view.split_visible(view.place(fields), &mask).0 {
                let placed = Placed {
                    class: *class,
                    position,
                    name: name.clone(),
                };
                seen.insert(name, placed);
            }
        }
        fields.iter().filter_map(|name| seen.remove(name)).collect()
    }
}

/// To see a record with its fields.
pub const READ: Operation<'static> = Operation::Read {
    depth: PrefetchDepth::Detail,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::{PARTNER, PAYMENT};
    use ogar_auth::user::{AuthContext, User, UserId};

    fn somebody(roles: &[&str]) -> AuthenticatedUser {
        AuthenticatedUser {
            user: User {
                id: UserId(7),
                subject: "oidc:7".to_owned(),
                tenant: 0,
                roles: roles.iter().map(|r| (*r).to_owned()).collect(),
                memberships: Vec::new(),
                bindings: Vec::new(),
                key_refs: Vec::new(),
            },
            auth: AuthContext::kiosk(),
        }
    }

    fn names(all: &[&str]) -> Vec<String> {
        all.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn a_role_opens_both_graphs_and_no_other_field() {
        let role = |key: &str, user| Role {
            key: key.to_owned(),
            user,
            acts: false,
        };
        let shown = names(&["partner_id", "name", "amount_total"]);
        let rights = Rights::new(vec![role("a", 5), role("b", 6)], &[(MOVE, shown.clone())])
            .expect("they are known");
        assert_eq!(rights.user_of(["1/b", "1/a"]), Some(5));
        assert_eq!(rights.user_of(["1/c"]), None);

        let mut asked = shown.clone();
        asked.push("narration".to_owned());
        let seen = rights.visible(&somebody(&["1/b"]), MOVE, &asked);
        let seen_names: Vec<&str> = seen.iter().map(|p| &*p.name).collect();
        assert_eq!(seen_names, shown);
        let classes: std::collections::BTreeSet<u16> = seen.iter().map(|p| p.class).collect();
        assert_eq!(classes.into_iter().collect::<Vec<_>>(), [0x0202, 0x020E]);
        assert!(rights.visible(&somebody(&["1/c"]), MOVE, &asked).is_empty());
        assert!(rights.visible(&somebody(&[]), MOVE, &asked).is_empty());
        // Who may read may not do anything else, and who may not has no way.
        assert!(rights.may(&somebody(&["1/b"]), MOVE, READ));
        let post = Operation::Act { action: "post" };
        assert!(!rights.may(&somebody(&["1/b"]), MOVE, post));
        let write = Operation::Write { predicate: "name" };
        assert!(!rights.may(&somebody(&["1/b"]), MOVE, write));
        assert!(!rights.may(&somebody(&["1/c"]), MOVE, READ));
    }

    /// `name` stands on the second graph, and nothing here on the first.
    #[test]
    fn fields_of_one_graph_are_enough_for_a_way() {
        let role = Role {
            key: "a".to_owned(),
            user: 5,
            acts: false,
        };
        let shown = names(&["name"]);
        let rights = Rights::new(vec![role], &[(MOVE, shown.clone())]).expect("it is known");
        let who = somebody(&["1/a"]);
        let seen = rights.visible(&who, MOVE, &shown);
        assert_eq!((seen.len(), seen[0].class), (1, 0x020E));
        assert!(rights.may(&who, MOVE, READ));
        assert!(!rights.may(&who, MOVE, Operation::Act { action: "post" }));
    }

    /// Whoever may press buttons sees what a reader sees, and writes no field.
    #[test]
    fn to_act_is_said_of_a_role() {
        let role = |key: &str, acts| Role {
            key: key.to_owned(),
            user: 5,
            acts,
        };
        let shown = names(&["partner_id", "name"]);
        let roles = vec![role("a", false), role("b", true)];
        let rights = Rights::new(roles, &[(MOVE, shown.clone())]).expect("they are known");
        let post = Operation::Act {
            action: "action_post",
        };
        let write = Operation::Write { predicate: "name" };
        let (reads, acts) = (somebody(&["1/a"]), somebody(&["1/b"]));
        assert_eq!(
            rights.visible(&acts, MOVE, &shown),
            rights.visible(&reads, MOVE, &shown)
        );
        assert!(rights.may(&acts, MOVE, post.clone()) && rights.may(&acts, MOVE, READ));
        assert!(!rights.may(&acts, MOVE, write) && !rights.may(&reads, MOVE, post.clone()));
        // Of two roles the one that the settings have first is held.
        assert!(!rights.may(&somebody(&["1/b", "1/a"]), MOVE, post.clone()));
        assert!(!rights.may(&somebody(&["1/c"]), MOVE, post));
    }

    /// A payment and a contact have each a class of their own, and what is open of one says
    /// nothing of another.
    #[test]
    fn each_model_has_its_own_fields() {
        let role = Role {
            key: "a".to_owned(),
            user: 5,
            acts: true,
        };
        let fields = [
            (PAYMENT, names(&["amount", "state"])),
            (PARTNER, names(&["email"])),
        ];
        let rights = Rights::new(vec![role], &fields).expect("they are known");
        let who = somebody(&["1/a"]);
        let of = |model| {
            let seen = rights.visible(&who, model, &names(&["state", "email", "amount"]));
            let seen = seen.into_iter().map(|place| (place.class, place.name));
            seen.collect::<Vec<_>>()
        };
        let payment = [(0x0205, "state".to_owned()), (0x0205, "amount".to_owned())];
        assert_eq!(of(PAYMENT), payment);
        assert_eq!(of(PARTNER), [(0x0204, "email".to_owned())]);
        assert!(of(MOVE).is_empty());
        let post = Operation::Act {
            action: "action_post",
        };
        assert!(rights.may(&who, PAYMENT, post.clone()));
        assert!(!rights.may(&who, MOVE, post));
    }

    #[test]
    fn a_field_that_is_none_stops_the_start() {
        let e = Rights::new(Vec::new(), &[(MOVE, names(&["name", "nonsense"]))]).err();
        assert!(e.expect("there is none").contains("nonsense"));
    }
}
