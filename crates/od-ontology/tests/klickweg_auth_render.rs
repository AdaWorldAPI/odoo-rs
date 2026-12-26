//! **Klickweg render behind login** — the account.move form, end to end through
//! OGAR's identity and authorization chain, with codebook positions.
//!
//! ```text
//!   Zitadel-style ID token ──ogar-oidc OidcVerifier──► ogar-auth VerifiedLogin
//!     ──► AuthenticatedUser ──ogar-rbac OgarRbac::authorize_user──► ScopedDecision
//!     ──visible_fields() ∩ form fields──► FieldView { position = codebook code }
//!     ──ogar-render-askama render_field_view──► markup, read back
//! ```
//!
//! Nothing here re-implements a link of that chain: the token is verified by
//! `ogar-oidc`, the login established by `ogar_auth::federation::establish`,
//! the decision computed by `ogar-rbac` (over the generic `lance-graph-rbac`
//! kernel), and the surface rendered by `ogar-render-askama`. This file only
//! supplies fixtures: a signing key, a user bound to the token's subject, and a
//! grant policy (`GrantSource`) for one role.
//!
//! Positions are the append-only codebook codes (`data/codebook.tsv`), never a
//! sorted universe, so a field keeps its position when the model gains fields.
//! `account.move` has more than 256 fields: its codebook continues in
//! `account_move.field#2`, and one `WideFieldMask` (u8 positions) addresses
//! one page. A classid is one graph, so the second page is a graph of its own,
//! OGAR's `commercial_document_ext`, granted and rendered independently of
//! `commercial_document` (`ACCOUNT_MOVE_GRAPHS`).

use std::collections::{BTreeMap, BTreeSet};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use lance_graph_contract::class_view::WideFieldMask;
use lance_graph_contract::ogar_codebook::{render_classid, AppPrefix};
use lance_graph_contract::property::PrefetchDepth;
use lance_graph_contract::rbac::{ActorId, ClassGrant, ClassId, OpMask, Operation, RoleId};
use od_ontology::codebook::Codebook;
use od_ontology::codebook_page::{CodebookPage, ACCOUNT_MOVE_GRAPHS};
use od_ontology::field_census::census;
use od_ontology::{codebook_wide_mask, extract_view_fields, mint_codebook_mask};
use ogar_auth::federation::{establish, LoginError, TrustedIssuers};
use ogar_auth::identity::{ExternalIdentity, ExternalSubject, Issuer};
use ogar_auth::user::{AuthenticatedUser, LocalUserStore, ProviderId, User, UserId};
use ogar_encryption::sign::Keypair;
use ogar_oidc::{Client, IdToken, KeySet, OidcVerifier};
use ogar_rbac::{GrantSource, OgarRbac};
use ogar_render_askama::field_view::{render_field_view, FieldView};
use serde_json::json;

const FORM_XML: &str = include_str!("../../../data/account_move_form_view.xml");
const CODEBOOK: &str = include_str!("../../../data/codebook.tsv");

const ISSUER: &str = "https://zitadel.example";
const CLIENT_ID: &str = "odoo-rs";
const ZITADEL: ProviderId = ProviderId("zitadel");
const NOW: u64 = 1_800_000_000;

/// `commercial_document`, the canonical concept `account.move` lands on.
const CONCEPT: u16 = 0x0202;
const PAGE_1: &str = "account_move.field";

const VIEWER: RoleId = "invoice_viewer";

// ── the chain's fixtures ────────────────────────────────────────────────────

fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

fn key() -> Keypair {
    Keypair::from_seed(&[7u8; 32])
}

/// A signed ID token for `sub`, as a Zitadel issuer would mint it.
fn id_token(sub: &str) -> IdToken {
    let header = json!({ "alg": "EdDSA", "typ": "JWT", "kid": "k1" });
    let claims = json!({
        "iss": ISSUER, "sub": sub, "aud": CLIENT_ID, "iat": NOW, "exp": NOW + 300,
    });
    let input = format!(
        "{}.{}",
        b64(header.to_string().as_bytes()),
        b64(claims.to_string().as_bytes())
    );
    let sig = key().sign(input.as_bytes());
    IdToken {
        token: format!("{input}.{}", b64(&sig)),
        now_unix: NOW,
        nonce: None,
    }
}

fn verifier() -> OidcVerifier {
    let jwks = json!({ "keys": [{
        "kty": "OKP", "crv": "Ed25519", "kid": "k1", "use": "sig",
        "x": b64(&key().public_key()),
    }]});
    let keys = KeySet::from_jwks_json(jwks.to_string().as_bytes()).expect("jwks");
    let mut v = OidcVerifier::new();
    v.add_client(Client::new(issuer(), CLIENT_ID, keys));
    v
}

fn issuer() -> Issuer {
    Issuer::new(ISSUER).expect("issuer")
}

fn trusted() -> TrustedIssuers {
    let mut t = TrustedIssuers::new();
    t.insert(issuer(), ZITADEL).expect("trust");
    t
}

/// Two canonical users, each bound to one Zitadel subject.
fn store() -> LocalUserStore {
    let mut s = LocalUserStore::new();
    for (id, sub, roles) in [(1, "viewer-sub", vec![VIEWER]), (2, "nobody-sub", vec![])] {
        s.insert(User {
            id: UserId(id),
            subject: format!("user-{id}"),
            tenant: 1,
            roles: roles.into_iter().map(str::to_owned).collect(),
            memberships: Vec::new(),
            bindings: Vec::new(),
            key_refs: Vec::new(),
        });
        let ext = ExternalIdentity::new(issuer(), ExternalSubject::new(sub).expect("sub"));
        s.bind_external(UserId(id), ext).expect("bind");
    }
    s
}

fn login(sub: &str) -> AuthenticatedUser {
    let store = store();
    establish(&verifier(), &trusted(), &id_token(sub), &store)
        .expect("federated login")
        .into_authenticated_user()
}

/// The grant policy: `invoice_viewer` may read `commercial_document`, limited
/// to the page-1 positions in `visible`.
struct Policy {
    visible: WideFieldMask,
    grants: Vec<ClassGrant>,
}

impl GrantSource for Policy {
    fn roles_of(&self, actor: ActorId<'_>) -> &[RoleId] {
        if actor == "user-1" {
            &[VIEWER]
        } else {
            &[]
        }
    }
    fn grants_of(&self, role: RoleId) -> &[ClassGrant] {
        if role == VIEWER {
            &self.grants
        } else {
            &[]
        }
    }
    fn field_mask_of(&self, role: RoleId, concept: u16) -> Option<WideFieldMask> {
        (role == VIEWER && concept == CONCEPT).then(|| self.visible.clone())
    }
}

// ── the form, placed on codebook pages ──────────────────────────────────────

/// Codebook page 1 as the class view: the positions DT64, RBAC and the
/// rendered markup share.
fn page_1(cb: &Codebook) -> CodebookPage {
    CodebookPage::new(cb, &census().fields, "odoo:account_move", CONCEPT, PAGE_1)
}

/// The form's top-level fields: the ones on page 1 with their codes, the ones
/// on page 2, and the ones without a code.
fn form_fields(cb: &Codebook) -> (Vec<(u8, String)>, Vec<String>, Vec<String>) {
    let views = extract_view_fields(FORM_XML);
    let form = views
        .iter()
        .find(|v| v.model == "account.move")
        .expect("the account.move form view");
    let page1 = page_1(cb).place(&form.fields);
    let (mut page2, mut missing) = (Vec::new(), Vec::new());
    for f in &form.fields {
        match cb.code_of(&format!("odoo:account_move.{f}")) {
            Some((PAGE_1, _)) => {}
            Some((_, _)) => page2.push(f.clone()),
            None => missing.push(f.clone()),
        }
    }
    (page1, page2, missing)
}

/// The policy hides every amount on the form and shows the rest of page 1.
/// The grant is minted by the codebook minter and bound to page 1, so a mask
/// minted over another page is refused rather than reinterpreted.
fn policy(cb: &Codebook, page1: &[(u8, String)]) -> Policy {
    let shown: Vec<String> = page1
        .iter()
        .filter(|(_, f)| !f.contains("amount"))
        .map(|(_, f)| f.clone())
        .collect();
    let grant = mint_codebook_mask(cb, &census().fields, "odoo:account_move", PAGE_1, &shown);
    assert!(grant.refused.is_empty(), "{:?}", grant.refused);
    Policy {
        visible: codebook_wide_mask(&grant, PAGE_1).expect("minted over page 1"),
        grants: vec![ClassGrant::new(CONCEPT, OpMask::READ)],
    }
}

fn class() -> ClassId {
    render_classid(AppPrefix::Odoo.prefix(), CONCEPT)
}

/// Authorizes `who`, renders the page-1 fields it may see, and reads every
/// rendered field back from the markup as `position -> label`.
fn render_for(
    who: &AuthenticatedUser,
    cb: &Codebook,
    page1: &[(u8, String)],
) -> BTreeMap<u8, String> {
    let page = page_1(cb);
    let rbac = OgarRbac::new(policy(cb, page1));
    let read = Operation::Read {
        depth: PrefetchDepth::Detail,
    };
    let visible = rbac.authorize_user(who, class(), read).visible_fields();
    let (shown, _) = page.split_visible(page1.to_vec(), &visible);
    let fields: Vec<FieldView> = shown
        .iter()
        .map(|(c, f)| FieldView {
            position: *c,
            label: f.clone(),
            predicate: page.predicate(f),
            value: String::new(),
        })
        .collect();
    let html = render_field_view(
        CONCEPT,
        "commercial_document",
        "",
        "account.move",
        &fields,
        &[],
    )
    .expect("fieldview renders");
    read_back(&html)
}

/// `position -> label` for every field in the rendered markup.
fn read_back(html: &str) -> BTreeMap<u8, String> {
    let mut out = BTreeMap::new();
    for chunk in html.split("data-field-pos=\"").skip(1) {
        let pos: u8 = chunk[..chunk.find('"').expect("closing quote")]
            .parse()
            .expect("a u8 position");
        let start = chunk
            .find("<dt class=\"fieldview-label\">")
            .expect("a label")
            + "<dt class=\"fieldview-label\">".len();
        let label = &chunk[start..start + chunk[start..].find("</dt>").expect("label end")];
        assert!(
            out.insert(pos, label.to_owned()).is_none(),
            "position {pos} rendered twice"
        );
    }
    out
}

// ── tests ───────────────────────────────────────────────────────────────────

#[test]
fn the_form_lands_on_two_codebook_pages() {
    let cb = Codebook::from_tsv(CODEBOOK).unwrap();
    let (page1, page2, missing) = form_fields(&cb);
    // G1b closed the gap: the ten form fields the SPO harvest never saw
    // (declared in the pinned file, or `id` from the ORM) are admitted by the
    // field census and appended to page 2, so every form field has a code.
    assert!(
        missing.is_empty(),
        "form fields without a code: {missing:?}"
    );
    for name in FORMERLY_UNHARVESTED {
        assert!(page2.iter().any(|f| f == name), "{name} is on page 2");
    }
    // Pinned on the committed form view and codebook.
    assert_eq!((page1.len(), page2.len()), (PAGE1_FIELDS, PAGE2_FIELDS));
}

#[test]
fn a_verified_viewer_sees_exactly_the_granted_positions() {
    let cb = Codebook::from_tsv(CODEBOOK).unwrap();
    let (page1, _, _) = form_fields(&cb);
    let viewer = login("viewer-sub");
    assert_eq!(viewer.user.id, UserId(1));

    let shown: BTreeSet<u8> = render_for(&viewer, &cb, &page1).into_keys().collect();
    let expected: BTreeSet<u8> = page1
        .iter()
        .filter(|(_, f)| !f.contains("amount"))
        .map(|&(c, _)| c)
        .collect();
    let hidden: BTreeSet<u8> = page1
        .iter()
        .filter(|(_, f)| f.contains("amount"))
        .map(|&(c, _)| c)
        .collect();
    assert_eq!(shown, expected);
    // The policy must bite: some form field is hidden, most are shown.
    assert!(!hidden.is_empty() && shown.len() > hidden.len());
    assert!(shown.is_disjoint(&hidden));
}

#[test]
fn a_verified_user_without_the_role_sees_nothing() {
    let cb = Codebook::from_tsv(CODEBOOK).unwrap();
    let (page1, _, _) = form_fields(&cb);
    let nobody = login("nobody-sub");
    assert_eq!(nobody.user.id, UserId(2));
    assert!(render_for(&nobody, &cb, &page1).is_empty());
}

#[test]
fn a_token_from_an_untrusted_signer_never_reaches_authorization() {
    // Same claims, signed with a key the issuer's JWKS does not carry.
    let forged = {
        let mut t = id_token("viewer-sub");
        let (input, _) = t.token.rsplit_once('.').unwrap();
        let sig = Keypair::from_seed(&[8u8; 32]).sign(input.as_bytes());
        t.token = format!("{input}.{}", b64(&sig));
        t
    };
    let r = establish(&verifier(), &trusted(), &forged, &store());
    assert!(matches!(r, Err(LoginError::Verify(_))));
}

#[test]
fn rendered_positions_are_codebook_codes_not_view_order() {
    let cb = Codebook::from_tsv(CODEBOOK).unwrap();
    let (page1, _, _) = form_fields(&cb);
    let shown = render_for(&login("viewer-sub"), &cb, &page1);
    assert!(!shown.is_empty());
    // Read from the markup: each rendered field sits at the code the codebook
    // gives its own name, so a field drawn at another field's position fails.
    for (pos, label) in &shown {
        assert_eq!(
            cb.code_of(&format!("odoo:account_move.{label}")),
            Some((PAGE_1, *pos)),
            "rendered {label:?} at position {pos}"
        );
    }
    // And the codes are not simply 0..n in form order.
    let in_form_order: Vec<u8> = page1.iter().map(|&(c, _)| c).collect();
    let naive: Vec<u8> = (0..u8::try_from(page1.len()).unwrap()).collect();
    assert_ne!(in_form_order, naive);
}

/// A role granted on both graphs of `account.move`: `first` on
/// `commercial_document`, `second` on `commercial_document_ext`.
struct TwoGraphs {
    masks: Vec<(u16, WideFieldMask)>,
    grants: Vec<ClassGrant>,
}

impl GrantSource for TwoGraphs {
    fn roles_of(&self, actor: ActorId<'_>) -> &[RoleId] {
        if actor == "user-1" {
            &[VIEWER]
        } else {
            &[]
        }
    }
    fn grants_of(&self, role: RoleId) -> &[ClassGrant] {
        if role == VIEWER {
            &self.grants
        } else {
            &[]
        }
    }
    fn field_mask_of(&self, role: RoleId, concept: u16) -> Option<WideFieldMask> {
        if role != VIEWER {
            return None;
        }
        self.masks
            .iter()
            .find_map(|(c, m)| (*c == concept).then(|| m.clone()))
    }
}

/// What `who` may see of the graph with left half `concept`.
fn visible_in(rbac: &OgarRbac<TwoGraphs>, who: &AuthenticatedUser, concept: u16) -> WideFieldMask {
    let read = Operation::Read {
        depth: PrefetchDepth::Detail,
    };
    rbac.authorize_user(who, render_classid(AppPrefix::Odoo.prefix(), concept), read)
        .visible_fields()
}

#[test]
fn the_second_graph_is_granted_and_rendered_on_its_own() {
    let cb = Codebook::from_tsv(CODEBOOK).unwrap();
    let facts = census().fields;
    let views = extract_view_fields(FORM_XML);
    let form = views.iter().find(|v| v.model == "account.move").unwrap();
    let (page_2, ext) = ACCOUNT_MOVE_GRAPHS[1];
    assert_eq!(ACCOUNT_MOVE_GRAPHS[0], (PAGE_1, CONCEPT));
    assert_ne!(ext, CONCEPT);
    let second = CodebookPage::new(&cb, &facts, "odoo:account_move", ext, page_2);
    let placed = second.place(&form.fields);
    assert_eq!(placed.len(), PAGE2_FIELDS);

    // Grant position 5 of the first graph and every form field of the second
    // but `partner_id`.
    let withheld = "partner_id";
    let granted: Vec<String> = placed
        .iter()
        .filter(|(_, f)| f != withheld)
        .map(|(_, f)| f.clone())
        .collect();
    let grant = mint_codebook_mask(&cb, &facts, "odoo:account_move", page_2, &granted);
    assert!(grant.refused.is_empty(), "{:?}", grant.refused);
    // A mask minted over the second page is refused as a mask of the first.
    assert!(codebook_wide_mask(&grant, PAGE_1).is_err());
    let rbac = OgarRbac::new(TwoGraphs {
        masks: vec![
            (CONCEPT, WideFieldMask::from_positions(&[5])),
            (ext, codebook_wide_mask(&grant, page_2).unwrap()),
        ],
        grants: vec![
            ClassGrant::new(CONCEPT, OpMask::READ),
            ClassGrant::new(ext, OpMask::READ),
        ],
    });
    let viewer = login("viewer-sub");

    // The two graphs answer independently: the first shows position 5 only,
    // the second shows its own grant, and neither is the other's mask.
    let first = visible_in(&rbac, &viewer, CONCEPT);
    let visible = visible_in(&rbac, &viewer, ext);
    assert!(first.has(5));
    assert_ne!(first, visible);
    let (shown, hidden) = second.split_visible(placed, &visible);
    assert_eq!(hidden.len(), 1);
    assert_eq!(hidden[0].1, withheld);
    assert_eq!(shown.len(), PAGE2_FIELDS - 1);
    // A second-graph position that the first graph's grant does not hold is
    // shown, so the second mask was not read through the first.
    assert!(shown.iter().any(|(c, _)| !first.has(*c)));

    // Rendered under the second graph's classid, at second-page codes.
    let fields: Vec<FieldView> = shown
        .iter()
        .map(|(c, f)| FieldView {
            position: *c,
            label: f.clone(),
            predicate: second.predicate(f),
            value: String::new(),
        })
        .collect();
    let html = render_field_view(
        ext,
        "commercial_document_ext",
        "",
        "account.move",
        &fields,
        &[],
    )
    .unwrap();
    assert!(html.contains(&format!("data-class-id=\"0x{ext:04X}\"")));
    let back = read_back(&html);
    assert_eq!(back.len(), shown.len());
    for (pos, label) in &back {
        assert_eq!(
            cb.code_of(&format!("odoo:account_move.{label}")),
            Some((page_2, *pos))
        );
    }
    // Without the role, the second graph shows nothing either.
    assert!(visible_in(&rbac, &login("nobody-sub"), ext).is_empty());
}

const PAGE1_FIELDS: usize = 44;
const PAGE2_FIELDS: usize = 42;
const FORMERLY_UNHARVESTED: &[&str] = &[
    "id",
    "statement_id",
    "tax_calculation_rounding_method",
    "is_sale_installed",
    "tax_cash_basis_origin_move_id",
    "user_id",
    "invoice_origin",
    "qr_code_method",
    "invoice_cash_rounding_id",
    "reversed_entry_id",
];
