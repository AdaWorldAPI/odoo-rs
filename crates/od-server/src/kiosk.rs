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

use std::collections::BTreeMap;
use std::sync::LazyLock;

use lance_graph_contract::class_view::WideFieldMask;
use lance_graph_contract::ogar_codebook::{render_classid, AppPrefix};
use lance_graph_contract::property::PrefetchDepth;
use lance_graph_contract::rbac::{ActorId, ClassGrant, OpMask, Operation, RoleId};
use od_ontology::behaviour_ledger::{ledger, Gap, Mapping, Row};
use od_ontology::codebook::Codebook;
use od_ontology::codebook_page::{CodebookPage, ACCOUNT_MOVE_GRAPHS};
use od_ontology::extract_view_fields;
use od_ontology::field_census::{census, FieldFacts, Standing, MODEL};
use od_ontology::method_census::{self, MethodFacts};
use od_ontology::{codebook_wide_mask, mint_codebook_mask, Refusal};
use ogar_auth::user::{AuthContext, AuthenticatedUser, User, UserId};
use ogar_rbac::{GrantSource, OgarRbac};
use ogar_render_askama::field_view::{render_field_view, FieldView};

const FORM_XML: &str = include_str!("../../../data/account_move_form_view.xml");
const CODEBOOK: &str = include_str!("../../../data/codebook.tsv");
const POLICY: &str = include_str!("../../../data/kiosk_policy.conf");

/// The kiosk role, as `kiosk_policy.conf` names it.
const KIOSK: RoleId = "kiosk";

/// `kiosk_policy.conf`, parsed.
pub struct Policy {
    /// The graphs (classid left halves) the role may READ.
    concepts: Vec<u16>,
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
        let (mut role, mut concepts, mut hide) = (None, Vec::new(), Vec::new());
        for line in conf.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (k, v) = line.split_once('=').expect("policy line is key=value");
            match k {
                "role" => role = Some(v.to_owned()),
                "concept" => {
                    let hex = v.strip_prefix("0x").expect("concept is 0x-hex");
                    concepts.push(u16::from_str_radix(hex, 16).expect("concept is a u16"));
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
        assert!(!concepts.is_empty(), "policy names a concept");
        Self {
            concepts,
            hide_contains: hide,
        }
    }

    fn hides(&self, field: &str) -> bool {
        self.hide_contains
            .iter()
            .any(|t| field.contains(t.as_str()))
    }
}

/// The grant source the kiosk policy yields: one mask per granted graph.
struct Grants {
    masks: Vec<(u16, WideFieldMask)>,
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
        if role != KIOSK {
            return None;
        }
        self.masks
            .iter()
            .find_map(|(c, m)| (*c == concept).then(|| m.clone()))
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

/// Where one form field ends up for the kiosk user. Every form field gets
/// exactly one entry, so nothing disappears silently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ledger {
    /// Admitted, in a graph, granted: rendered.
    Visible,
    /// Admitted, in a graph, the policy withholds it (the field, or READ on
    /// its graph).
    Denied,
    /// Admitted and positioned, but on a codebook page no graph binds.
    Unbound,
    /// Has a position, but the field census does not admit it as a field.
    NotAdmitted(Standing),
    /// No codebook position.
    Unpositioned,
}

/// One graph of the form: a codebook page under its own classid.
pub struct GraphScreen {
    /// The classid's left half the page is granted and rendered under.
    pub concept: u16,
    /// The codebook page.
    pub page: &'static str,
    /// Fields rendered, as `(position, name)`.
    pub shown: Vec<(u8, String)>,
    /// Fields the policy hides.
    pub hidden: Vec<String>,
    /// The rendered fieldview markup of this graph.
    pub html: String,
}

/// What the account.move form screen consists of for the kiosk user.
pub struct Screen {
    /// One entry per form field, in form order.
    pub ledger: Vec<(String, Ledger)>,
    /// The form's graphs, in [`ACCOUNT_MOVE_GRAPHS`] order.
    pub graphs: Vec<GraphScreen>,
    /// Form fields on a codebook page no graph binds.
    pub unbound: Vec<String>,
    /// Form fields the harvest never saw, so they have no code.
    pub unharvested: Vec<String>,
}

/// The form fields, split by graph and admission.
struct Split {
    /// Per graph of [`ACCOUNT_MOVE_GRAPHS`]: the admitted fields on its page.
    placed: Vec<Vec<(u8, String)>>,
    unbound: Vec<String>,
    unharvested: Vec<String>,
    not_admitted: Vec<(String, Standing)>,
}

/// Splits form fields by position and admission, through the one codebook
/// minter (`mint_codebook_mask`). A graph's basis is its page ∩ admitted: a
/// position the census does not admit is never placed in a grant, whatever the
/// policy says.
fn split(
    fields: &[String],
    cb: &Codebook,
    facts: &BTreeMap<String, FieldFacts>,
    views: &[CodebookPage],
) -> Split {
    let mut s = Split {
        placed: views.iter().map(|v| v.place(fields)).collect(),
        unbound: Vec::new(),
        unharvested: Vec::new(),
        not_admitted: Vec::new(),
    };
    let first = views.first().expect("the form has a graph");
    let m = mint_codebook_mask(cb, facts, MODEL, first.page(), fields);
    for (f, why) in &m.refused {
        match why {
            Refusal::NoPosition => s.unharvested.push(f.clone()),
            Refusal::OtherPage(p) => {
                if !views.iter().any(|v| v.page() == p) {
                    s.unbound.push(f.clone());
                }
            }
            Refusal::NotAdmitted(st) => s.not_admitted.push((f.clone(), *st)),
        }
    }
    debug_assert!(s.placed[0]
        .iter()
        .all(|&(c, _)| m.words.is_set(usize::from(c))));
    s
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

    let facts = census().fields;
    let pages: Vec<CodebookPage> = ACCOUNT_MOVE_GRAPHS
        .iter()
        .map(|&(page, concept)| CodebookPage::new(&cb, &facts, MODEL, concept, page))
        .collect();
    let Split {
        placed,
        unbound,
        unharvested,
        not_admitted,
    } = split(&form.fields, &cb, &facts, &pages);

    // One mask per graph the policy grants, each minted over that graph's own
    // page; a graph the policy does not name gets no grant at all.
    let mut source = Grants {
        masks: Vec::new(),
        grants: Vec::new(),
    };
    for (&(page, concept), on_page) in ACCOUNT_MOVE_GRAPHS.iter().zip(&placed) {
        if !policy.concepts.contains(&concept) {
            continue;
        }
        let granted: Vec<String> = on_page
            .iter()
            .filter(|(_, f)| !policy.hides(f))
            .map(|(_, f)| f.clone())
            .collect();
        let grant = mint_codebook_mask(&cb, &facts, MODEL, page, &granted);
        let mask = codebook_wide_mask(&grant, page).expect("the grant is minted over its page");
        source.masks.push((concept, mask));
        source.grants.push(ClassGrant::new(concept, OpMask::READ));
    }
    let rbac = OgarRbac::new(source);
    let mut graphs = Vec::new();
    for ((&(page, concept), view), on_page) in ACCOUNT_MOVE_GRAPHS.iter().zip(&pages).zip(placed) {
        let class = render_classid(AppPrefix::Odoo.prefix(), concept);
        let read = Operation::Read {
            depth: PrefetchDepth::Detail,
        };
        let visible = rbac
            .authorize_user(&kiosk_user(), class, read)
            .visible_fields();
        let (shown, hidden) = view.split_visible(on_page, &visible);
        let fields: Vec<FieldView> = shown
            .iter()
            .map(|(c, f)| FieldView {
                position: *c,
                label: f.clone(),
                predicate: view.predicate(f),
                value: String::new(),
            })
            .collect();
        let concept_name = od_ontology::class_ids::ALL
            .iter()
            .find_map(|&(n, c)| (c == concept).then_some(n))
            .expect("the graph is a codebook concept");
        let html = render_field_view(
            concept,
            concept_name,
            "",
            &format!("account.move (kiosk), {page}"),
            &fields,
            &[],
        )
        .expect("fieldview renders");
        graphs.push(GraphScreen {
            concept,
            page,
            shown,
            hidden: hidden.into_iter().map(|(_, f)| f).collect(),
            html,
        });
    }

    let ledger = form
        .fields
        .iter()
        .map(|f| {
            let at = |v: &[String]| v.iter().any(|x| x == f);
            let l = if graphs.iter().any(|g| g.shown.iter().any(|(_, x)| x == f)) {
                Ledger::Visible
            } else if graphs.iter().any(|g| at(&g.hidden)) {
                Ledger::Denied
            } else if at(&unbound) {
                Ledger::Unbound
            } else if let Some((_, s)) = not_admitted.iter().find(|(x, _)| x == f) {
                Ledger::NotAdmitted(*s)
            } else {
                debug_assert!(at(&unharvested), "{f} has no ledger entry");
                Ledger::Unpositioned
            };
            (f.clone(), l)
        })
        .collect();

    Screen {
        ledger,
        graphs,
        unbound,
        unharvested,
    }
}

/// The committed facts the field pages read, built once: the per-method
/// census (G5a) and the behaviour ledger (G5b, which lifts the pinned source).
static METHODS: LazyLock<BTreeMap<String, MethodFacts>> = LazyLock::new(method_census::census);
static LEDGER: LazyLock<BTreeMap<String, Row>> = LazyLock::new(ledger);
static FORM: LazyLock<Screen> = LazyLock::new(account_move_form);

/// What the methods of account.move do with one form field.
pub struct FieldBehaviour {
    /// The field's codebook `(page, code)`.
    pub position: Option<(String, u8)>,
    /// Its kiosk-ledger entry.
    pub ledger: Ledger,
    /// Methods that compute it (`emitted_by`).
    pub computed_by: Vec<String>,
    /// Methods that read it directly.
    pub read_by: Vec<String>,
    /// Methods that write it.
    pub written_by: Vec<String>,
    /// Methods that write it only when blank.
    pub written_if_blank_by: Vec<String>,
}

/// The behaviour of form field `name`, or `None` when `name` is not a form
/// field or the kiosk policy withholds it (a withheld field is not served in
/// any form).
#[must_use]
pub fn field_behaviour(name: &str) -> Option<FieldBehaviour> {
    let (_, entry) = FORM.ledger.iter().find(|(f, _)| f == name)?;
    if *entry == Ledger::Denied {
        return None;
    }
    let pick = |f: fn(&MethodFacts) -> &std::collections::BTreeSet<String>| {
        METHODS
            .values()
            .filter(|m| f(m).contains(name))
            .map(|m| m.name.clone())
            .collect()
    };
    let cb = Codebook::from_tsv(CODEBOOK).expect("committed codebook parses");
    Some(FieldBehaviour {
        position: cb
            .code_of(&format!("{MODEL}.{name}"))
            .map(|(g, c)| (g.to_owned(), c)),
        ledger: *entry,
        computed_by: pick(|m| &m.computes),
        read_by: pick(|m| &m.reads),
        written_by: pick(|m| &m.writes),
        written_if_blank_by: pick(|m| &m.writes_if_blank),
    })
}

/// A method's G5b mapping, as the field page prints it.
fn mapping_label(method: &str) -> String {
    match LEDGER.get(method).map(|r| r.mapping) {
        Some(Mapping::Gate(c)) => format!("gate ({})", c.name()),
        Some(Mapping::PolyfillCandidate) => "polyfill candidate".to_owned(),
        Some(Mapping::MissingContract) => "missing native contract".to_owned(),
        Some(Mapping::MissingEvidence(g)) => format!(
            "missing evidence ({})",
            match g {
                Gap::WriteNotCaptured => "write not captured",
                Gap::DelegatesToEffect => "delegates to an effect",
                Gap::DelegatesNoEffect => "delegates",
                Gap::NoEvidence => "no evidence",
            }
        ),
        None => "not in the ledger".to_owned(),
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The field page: which methods compute, read and write the field, each with
/// its mapping onto the native contracts. Committed facts only, no values.
#[must_use]
pub fn field_page(name: &str) -> Option<String> {
    let b = field_behaviour(name)?;
    let n = escape(name);
    let section = |title: &str, methods: &[String]| {
        let items: String = methods
            .iter()
            .map(|m| format!("<li><code>{}</code>: {}</li>", escape(m), mapping_label(m)))
            .collect();
        format!("<h2>{title} ({})</h2><ul>{items}</ul>", methods.len())
    };
    let position = b
        .position
        .as_ref()
        .map_or("none".to_owned(), |(g, c)| format!("{g} {c}"));
    Some(format!(
        "<!doctype html><meta charset=utf-8><title>od-server kiosk: account.move.{n}</title>\
         <h1>account.move.{n}</h1>\
         <p>Codebook position: {position}. Kiosk ledger: {:?}.</p>{}{}{}{}\
         <p><a href=\"/kiosk/account.move\">back to the form</a></p>",
        b.ledger,
        section("Computed by", &b.computed_by),
        section("Read by", &b.read_by),
        section("Written by", &b.written_by),
        section("Written only if blank by", &b.written_if_blank_by),
    ))
}

/// The kiosk page: the rendered screen plus its named gaps.
#[must_use]
pub fn page() -> String {
    let s = account_move_form();
    let list = |v: &[String]| v.join(", ");
    let n = |want: fn(&Ledger) -> bool| s.ledger.iter().filter(|(_, l)| want(l)).count();
    let ledger = format!(
        "<p>Ledger: {} form fields = {} visible + {} denied + {} unbound + {} not admitted + {} unpositioned.</p>",
        s.ledger.len(),
        n(|l| *l == Ledger::Visible),
        n(|l| *l == Ledger::Denied),
        n(|l| *l == Ledger::Unbound),
        n(|l| matches!(l, Ledger::NotAdmitted(_))),
        n(|l| *l == Ledger::Unpositioned),
    );
    let graphs: String = s
        .graphs
        .iter()
        .map(|g| {
            format!(
                "<h2>Graph 0x{:04X} ({})</h2>\
                 <p>{} fields shown at codebook positions; {} hidden by <code>kiosk_policy.conf</code>.</p>{}",
                g.concept,
                escape(g.page),
                g.shown.len(),
                g.hidden.len(),
                g.html,
            )
        })
        .collect();
    format!(
        "<!doctype html><meta charset=utf-8><title>od-server kiosk: account.move</title>\
         <h1>account.move form, kiosk user</h1>{ledger}{graphs}\
         <h2>Not rendered</h2>\
         <p>No graph binds ({}): {}</p>\
         <p>Unharvested ({}, no code): {}</p>\
         <h2>Field behaviour</h2><p>{}</p>",
        s.unbound.len(),
        list(&s.unbound),
        s.unharvested.len(),
        list(&s.unharvested),
        s.ledger
            .iter()
            .filter(|(_, l)| *l != Ledger::Denied)
            .map(|(f, _)| format!(
                "<a href=\"/kiosk/account.move/field/{0}\">{0}</a>",
                escape(f)
            ))
            .collect::<Vec<_>>()
            .join(" "),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_form_field_has_exactly_one_ledger_entry() {
        let s = account_move_form();
        let form = extract_view_fields(FORM_XML);
        let form = form.iter().find(|v| v.model == "account.move").unwrap();
        assert_eq!(s.ledger.len(), form.fields.len());
        assert_eq!(s.ledger.len(), 86);
        let n = |want: fn(&Ledger) -> bool| s.ledger.iter().filter(|(_, l)| want(l)).count();
        assert_eq!(
            (
                n(|l| *l == Ledger::Visible),
                n(|l| *l == Ledger::Denied),
                n(|l| *l == Ledger::Unbound),
                n(|l| matches!(l, Ledger::NotAdmitted(_))),
                n(|l| *l == Ledger::Unpositioned),
            ),
            (84, 2, 0, 0, 0)
        );
        // The ledger agrees with the lists the page renders from.
        let shown: usize = s.graphs.iter().map(|g| g.shown.len()).sum();
        let hidden: usize = s.graphs.iter().map(|g| g.hidden.len()).sum();
        assert_eq!(n(|l| *l == Ledger::Visible), shown);
        assert_eq!(n(|l| *l == Ledger::Denied), hidden);
        assert_eq!(n(|l| *l == Ledger::Unbound), s.unbound.len());
    }

    #[test]
    fn a_grant_never_reaches_a_position_the_census_does_not_admit() {
        // Real form data has no positioned, non-admitted field today, so the
        // rule is exercised on names that hold page-1 positions but are not
        // fields: an ORM name, a relation path and a method.
        let cb = Codebook::from_tsv(CODEBOOK).unwrap();
        let facts = census().fields;
        let bad = ["browse", "company_id.country_code", "_check_total_amount"];
        let mut fields: Vec<String> = bad.iter().map(|&b| b.to_owned()).collect();
        fields.push("journal_id".to_owned());
        let bad_codes: Vec<u8> = bad
            .iter()
            .filter_map(|b| match cb.code_of(&format!("odoo:account_move.{b}")) {
                Some((p, c)) if p == ACCOUNT_MOVE_GRAPHS[0].0 => Some(c),
                _ => None,
            })
            .collect();
        assert!(!bad_codes.is_empty(), "some refused name sits on page 1");

        let (page, concept) = ACCOUNT_MOVE_GRAPHS[0];
        let pages = [CodebookPage::new(&cb, &facts, MODEL, concept, page)];
        let s = split(&fields, &cb, &facts, &pages);
        let page1 = &s.placed[0];
        // A policy that grants everything on the basis still cannot reach them.
        let granted: Vec<u8> = page1.iter().map(|&(c, _)| c).collect();
        let mask = WideFieldMask::from_positions(&granted);
        for c in &bad_codes {
            assert!(!mask.has(*c), "a grant reached refused position {c}");
        }
        assert_eq!(page1.len(), 1, "only the admitted control is on the basis");
        assert!(page1.iter().any(|(_, f)| f == "journal_id"));
        assert_eq!(s.not_admitted.len(), bad.len());
        assert!(s
            .not_admitted
            .iter()
            .all(|(_, st)| *st == Standing::OtherRepresentation));
    }
}
