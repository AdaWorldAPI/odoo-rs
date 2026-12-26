//! **Probe: do two field-position branches of one concept alias in RBAC?**
//!
//! `account.move` has 391 harvested fields; one `WideFieldMask` addresses 256
//! positions (u8), so its codebook continues on a second page
//! (`account_move.field#2`). Both pages belong to one business object, the
//! canonical concept `commercial_document` (0x0202). The question is whether
//! the existing authorization path can tell position N on page 1 from
//! position N on page 2.
//!
//! What the code says (lance-graph-contract and ogar-rbac at main):
//! - `ClassRbac::field_mask(role, class: ClassId)` takes the FULL 32-bit
//!   classid, and `ClassView::lens_fields(lens: u32)` already keys a second
//!   basis that shares a left half by the full classid.
//! - But `OgarRbac::field_mask` narrows the classid to its 16-bit concept
//!   (`classid_canon_compat`) before asking `GrantSource::field_mask_of(role,
//!   concept: u16)`, and `ClassGrant::permits` compares the same narrowed
//!   concept.
//!
//! So any classid that carries the concept 0x0202, whatever its right half,
//! gets the same grant and the same mask. This probe pins that, with a probe
//! value for the right half. It is why the second page is not a branch under
//! 0x0202: a classid is one graph, and the page is OGAR's
//! `commercial_document_ext`, a left half of its own, which RBAC does tell
//! apart (`klickweg_auth_render::the_second_graph_is_granted_and_rendered_on_its_own`).

use lance_graph_contract::class_view::WideFieldMask;
use lance_graph_contract::ogar_codebook::{render_classid, AppPrefix};
use lance_graph_contract::property::PrefetchDepth;
use lance_graph_contract::rbac::{ActorId, ClassGrant, ClassId, OpMask, Operation, RoleId};
use ogar_auth::user::{AuthContext, AuthenticatedUser, User, UserId};
use ogar_rbac::{GrantSource, OgarRbac};

const CONCEPT: u16 = 0x0202;
const ROLE: RoleId = "probe_role";

/// Grants READ on the concept and a mask of page-1 positions only.
struct PageOnePolicy {
    page1: WideFieldMask,
    grants: Vec<ClassGrant>,
}

impl GrantSource for PageOnePolicy {
    fn roles_of(&self, actor: ActorId<'_>) -> &[RoleId] {
        if actor == "probe" {
            &[ROLE]
        } else {
            &[]
        }
    }
    fn grants_of(&self, role: RoleId) -> &[ClassGrant] {
        if role == ROLE {
            &self.grants
        } else {
            &[]
        }
    }
    // The only key this trait offers is the 16-bit concept.
    fn field_mask_of(&self, role: RoleId, concept: u16) -> Option<WideFieldMask> {
        (role == ROLE && concept == CONCEPT).then(|| self.page1.clone())
    }
}

fn user() -> AuthenticatedUser {
    AuthenticatedUser {
        user: User {
            id: UserId(1),
            subject: "probe".to_owned(),
            tenant: 0,
            roles: vec![ROLE.to_owned()],
            memberships: Vec::new(),
            bindings: Vec::new(),
            key_refs: Vec::new(),
        },
        auth: AuthContext::kiosk(),
    }
}

fn visible(rbac: &OgarRbac<PageOnePolicy>, class: ClassId) -> WideFieldMask {
    let read = Operation::Read {
        depth: PrefetchDepth::Detail,
    };
    rbac.authorize_user(&user(), class, read).visible_fields()
}

/// Page 1 is the registered Odoo render classid; page 2 is any other classid
/// with the same concept (probe value, not an allocation).
fn classes() -> (ClassId, ClassId) {
    let page1 = render_classid(AppPrefix::Odoo.prefix(), CONCEPT);
    let page2 = page1 ^ 0x0000_0100;
    assert_ne!(page1, page2);
    (page1, page2)
}

#[test]
fn page_two_position_n_aliases_page_one_position_n() {
    // Grant page-1 position 5 and nothing on page 2.
    let rbac = OgarRbac::new(PageOnePolicy {
        page1: WideFieldMask::from_positions(&[5]),
        grants: vec![ClassGrant::new(CONCEPT, OpMask::READ)],
    });
    let (page1, page2) = classes();
    assert!(visible(&rbac, page1).has(5), "page 1 position 5 is granted");
    // Current behaviour: page 2 position 5 is granted too. This is the
    // aliasing defect; flip this assertion once masks are keyed by classid.
    assert!(
        visible(&rbac, page2).has(5),
        "page 2 position 5 no longer aliases page 1: flip this probe"
    );
    assert_eq!(visible(&rbac, page1), visible(&rbac, page2));
}

#[test]
fn the_probe_can_see_a_difference_when_the_concept_differs() {
    // Can-fire check: the comparison above is not vacuous. A classid of a
    // different concept gets no grant, so its visible set differs.
    let rbac = OgarRbac::new(PageOnePolicy {
        page1: WideFieldMask::from_positions(&[5]),
        grants: vec![ClassGrant::new(CONCEPT, OpMask::READ)],
    });
    let (page1, _) = classes();
    let other = render_classid(AppPrefix::Odoo.prefix(), 0x0203);
    assert!(visible(&rbac, page1).has(5));
    assert!(!visible(&rbac, other).has(5));
}
