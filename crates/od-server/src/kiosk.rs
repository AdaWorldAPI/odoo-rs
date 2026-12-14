//! `/kiosk` — screens rendered for the kiosk user, for checking a deployment.
//!
//! The kiosk user is the unauthenticated identity `ogar-auth` defines
//! (`AuthContext::kiosk()`). It goes through the same path as any other login:
//! `ogar-rbac`'s `OgarRbac::authorize_user` decides the field mask, and the
//! OGAR fieldview template (`ogar-render-askama`) renders the visible fields at
//! their append-only codebook positions (`data/codebook.tsv`). The grant comes
//! from `data/kiosk_policy.conf`.
//!
//! Nothing here reads the process environment. The page shows only committed
//! data: the form view, the codebook and the policy.

use lance_graph_contract::class_view::WideFieldMask;
use lance_graph_contract::ogar_codebook::{render_classid, AppPrefix};
use lance_graph_contract::property::PrefetchDepth;
use lance_graph_contract::rbac::{ActorId, ClassGrant, OpMask, Operation, RoleId};
use od_ontology::codebook::Codebook;
use od_ontology::extract_view_fields;
use ogar_auth::user::{AuthContext, AuthenticatedUser, User, UserId};
use ogar_rbac::{GrantSource, OgarRbac};
use ogar_render_askama::field_view::{render_field_view, FieldView};

const FORM_XML: &str = include_str!("../../../data/account_move_form_view.xml");
const CODEBOOK: &str = include_str!("../../../data/codebook.tsv");
const POLICY: &str = include_str!("../../../data/kiosk_policy.conf");

/// The codebook group a single field mask addresses (one 256-code page).
const PAGE_1: &str = "account_move.field";

/// The kiosk role, as `kiosk_policy.conf` names it.
const KIOSK: RoleId = "kiosk";

/// `kiosk_policy.conf`, parsed.
pub struct Policy {
    concept: u16,
    hide_contains: Vec<String>,
}

impl Policy {
    /// Parses `key=value` lines; `#` lines are comments.
    ///
    /// # Panics
    ///
    /// On a malformed or incomplete policy: it is committed data, so a bad
    /// file is a build-time defect, caught by the tests.
    #[must_use]
    pub fn parse(conf: &str) -> Self {
        let (mut role, mut concept, mut hide) = (None, None, Vec::new());
        for line in conf.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (k, v) = line.split_once('=').expect("policy line is key=value");
            match k {
                "role" => role = Some(v.to_owned()),
                "concept" => {
                    let hex = v.strip_prefix("0x").expect("concept is 0x-hex");
                    concept = Some(u16::from_str_radix(hex, 16).expect("concept is a u16"));
                }
                "hide_contains" => hide.extend(v.split(',').map(|t| t.trim().to_owned())),
                other => panic!("unknown policy key {other:?}"),
            }
        }
        assert_eq!(
            role.as_deref(),
            Some(KIOSK),
            "the policy grants the kiosk role"
        );
        Self {
            concept: concept.expect("policy names a concept"),
            hide_contains: hide,
        }
    }

    fn hides(&self, field: &str) -> bool {
        self.hide_contains
            .iter()
            .any(|t| field.contains(t.as_str()))
    }
}

/// The grant source the kiosk policy yields over one page of the form.
struct Grants {
    concept: u16,
    mask: WideFieldMask,
    grants: Vec<ClassGrant>,
}

impl GrantSource for Grants {
    fn roles_of(&self, actor: ActorId<'_>) -> &[RoleId] {
        if actor == "kiosk" {
            &[KIOSK]
        } else {
            &[]
        }
    }
    fn grants_of(&self, role: RoleId) -> &[ClassGrant] {
        if role == KIOSK {
            &self.grants
        } else {
            &[]
        }
    }
    fn field_mask_of(&self, role: RoleId, concept: u16) -> Option<WideFieldMask> {
        (role == KIOSK && concept == self.concept).then(|| self.mask.clone())
    }
}

/// The kiosk identity: unauthenticated, holding the kiosk role.
fn kiosk_user() -> AuthenticatedUser {
    AuthenticatedUser {
        user: User {
            id: UserId(0),
            subject: "kiosk".to_owned(),
            tenant: 0,
            roles: vec![KIOSK.to_owned()],
            memberships: Vec::new(),
            bindings: Vec::new(),
            key_refs: Vec::new(),
        },
        auth: AuthContext::kiosk(),
    }
}

/// What the account.move form screen consists of for the kiosk user.
pub struct Screen {
    /// The rendered fieldview markup.
    pub html: String,
    /// Page-1 fields rendered, as `(position, name)`.
    pub shown: Vec<(u8, String)>,
    /// Page-1 fields the policy hides.
    pub hidden: Vec<String>,
    /// Form fields on codebook page 2: they need a branch class view first.
    pub page2: Vec<String>,
    /// Form fields the harvest never saw, so they have no code.
    pub unharvested: Vec<String>,
}

/// Builds the account.move form screen for the kiosk user.
///
/// # Panics
///
/// Only on defects in committed data (codebook, form view, policy) or in the
/// fieldview template.
#[must_use]
pub fn account_move_form() -> Screen {
    let cb = Codebook::from_tsv(CODEBOOK).expect("committed codebook parses");
    let policy = Policy::parse(POLICY);
    let views = extract_view_fields(FORM_XML);
    let form = views
        .iter()
        .find(|v| v.model == "account.move")
        .expect("the account.move form view");

    let (mut page1, mut page2, mut unharvested) = (Vec::new(), Vec::new(), Vec::new());
    for f in &form.fields {
        match cb.code_of(&format!("odoo:account_move.{f}")) {
            Some((PAGE_1, code)) => page1.push((code, f.clone())),
            Some(_) => page2.push(f.clone()),
            None => unharvested.push(f.clone()),
        }
    }

    let granted: Vec<u8> = page1
        .iter()
        .filter(|(_, f)| !policy.hides(f))
        .map(|&(c, _)| c)
        .collect();
    let rbac = OgarRbac::new(Grants {
        concept: policy.concept,
        mask: WideFieldMask::from_positions(&granted),
        grants: vec![ClassGrant::new(policy.concept, OpMask::READ)],
    });
    let class = render_classid(AppPrefix::Odoo.prefix(), policy.concept);
    let read = Operation::Read {
        depth: PrefetchDepth::Detail,
    };
    let visible = rbac
        .authorize_user(&kiosk_user(), class, read)
        .visible_fields();

    let (shown, hidden): (Vec<_>, Vec<_>) = page1.into_iter().partition(|(c, _)| visible.has(*c));
    let fields: Vec<FieldView> = shown
        .iter()
        .map(|(c, f)| FieldView {
            position: *c,
            label: f.clone(),
            predicate: format!("odoo:account_move.{f}"),
            value: String::new(),
        })
        .collect();
    let html = render_field_view(
        policy.concept,
        "commercial_document",
        "",
        "account.move (kiosk)",
        &fields,
        &[],
    )
    .expect("fieldview renders");

    Screen {
        html,
        shown,
        hidden: hidden.into_iter().map(|(_, f)| f).collect(),
        page2,
        unharvested,
    }
}

/// The kiosk page: the rendered screen plus its named gaps.
#[must_use]
pub fn page() -> String {
    let s = account_move_form();
    let list = |v: &[String]| v.join(", ");
    format!(
        "<!doctype html><meta charset=utf-8><title>od-server kiosk: account.move</title>\
         <h1>account.move form, kiosk user</h1>\
         <p>{} fields shown at codebook positions; {} hidden by <code>kiosk_policy.conf</code>.</p>\
         {}\
         <h2>Not rendered</h2>\
         <p>Codebook page 2 ({}, needs a branch class view): {}</p>\
         <p>Unharvested ({}, no code): {}</p>",
        s.shown.len(),
        s.hidden.len(),
        s.html,
        s.page2.len(),
        list(&s.page2),
        s.unharvested.len(),
        list(&s.unharvested),
    )
}
