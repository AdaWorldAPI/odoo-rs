//! The `account.move` crosswalk with its closure (`od_ontology::closure`):
//! reads the model's own file cannot place resolve to the extension, base,
//! `base` extension or `BaseModel` that declares them, and what nothing
//! declares stays unresolved.

use std::collections::BTreeMap;

use od_ontology::closure::{self, Closure, Role};
use od_ontology::ore_crosswalk::{
    crosswalk, crosswalk_with_closure, InheritKind, OreCrosswalk, ReadKind, SlagReason, ORM_API,
};
use od_ontology::pinned_ore::{self, ODOO_REV, SOURCE_FILE};

const MODEL: &str = "account_move";

fn committed_closure() -> Closure {
    closure::committed().unwrap()
}

fn with(closure: &Closure) -> OreCrosswalk {
    crosswalk_with_closure(&pinned_ore::committed().unwrap(), MODEL, closure).unwrap()
}

/// The committed closure names the pinned source, the ore's ruff revision,
/// `account`'s dependency closure and the files it found, each with a digest.
#[test]
fn the_committed_closure_is_pinned_and_complete_for_its_roles() {
    let c = committed_closure();
    let provenance: serde_json::Value = serde_json::from_str(pinned_ore::ORE_PROVENANCE).unwrap();
    assert_eq!(c.source_commit, ODOO_REV);
    assert_eq!(c.model_file, SOURCE_FILE);
    assert_eq!(c.ruff_rev, provenance["ruff_rev"].as_str().unwrap());
    assert_eq!(c.addons.len(), 17);
    assert!(c.addons.contains(&"mail".to_string()));
    for outside in ["sms", "snailmail", "rating", "mass_mailing"] {
        assert!(!c.addons.contains(&outside.to_string()), "{outside}");
    }
    let roles: Vec<(&str, &str, Role)> = c
        .files
        .iter()
        .flat_map(|f| {
            f.models
                .iter()
                .map(move |m| (f.path.as_str(), m.model.as_str(), m.role))
        })
        .collect();
    assert_eq!(roles.len(), 16);
    for expected in [
        (
            "addons/account/models/account_payment.py",
            MODEL,
            Role::ModelExtension,
        ),
        (
            "addons/account/models/sequence_mixin.py",
            "sequence_mixin",
            Role::Base,
        ),
        (
            "addons/mail/models/mail_thread.py",
            "mail_thread",
            Role::Base,
        ),
        (
            "addons/portal/models/mail_thread.py",
            "mail_thread",
            Role::Base,
        ),
        ("addons/mail/models/models.py", "base", Role::BaseExtension),
    ] {
        assert!(roles.contains(&expected), "{expected:?}");
    }
    assert!(c
        .files
        .iter()
        .all(|f| f.sha256.len() == 64 && f.sha256.bytes().all(|b| b.is_ascii_hexdigit())));
    assert_eq!(c.framework.path, "odoo/orm/models.py");
    for member in ["env", "pool", "_ids", "_check_company_domain", "mapped"] {
        assert!(c.is_framework_member(member), "{member}");
    }
}

/// Every name of the hand-written [`ORM_API`] list is a member the closure
/// harvested from `BaseModel`, `AbstractModel` or `Model`. FAILS IF a name is
/// added to the list that the framework source does not declare.
#[test]
fn the_orm_api_list_is_a_subset_of_the_harvested_framework() {
    let c = committed_closure();
    let missing: Vec<&&str> = ORM_API
        .iter()
        .filter(|n| !c.is_framework_member(n))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

/// With the closure every read is placed, and the kinds still sum to every
/// read of the ore. FAILS IF a read is dropped or its kind moves unread.
#[test]
fn with_the_closure_every_read_is_placed() {
    let cw = with(&committed_closure());
    assert_eq!(
        cw.coverage.reads_by_kind.values().sum::<usize>(),
        cw.coverage.reads_field
    );
    // Pinned at Odoo 9cd6f090, ruff 4653ce68. Against the crosswalk without a
    // closure: the 39 unresolved reads became 29 inherited-method, 3
    // inherited-field, 2 extension-field, 1 class-attribute (`_sequence_index`)
    // and 3 relation-path reads, and `_check_company_domain` a `BaseModel`
    // name; `_name` moved from a `BaseModel` name to the model's own class
    // attribute. `name.replace` moved from a relation path to the field read
    // `name`: `name` is a Char, so `.replace` is a method on its value.
    let expected: BTreeMap<ReadKind, usize> = [
        (ReadKind::Field, 521),
        (ReadKind::AutomaticField, 21),
        (ReadKind::RelationPath, 89),
        (ReadKind::OwnMethod, 241),
        (ReadKind::OrmApi, 303),
        (ReadKind::ExtensionField, 2),
        (ReadKind::InheritedField, 3),
        (ReadKind::InheritedMethod, 29),
        (ReadKind::ClassAttribute, 2),
    ]
    .into_iter()
    .collect();
    assert_eq!(cw.coverage.reads_by_kind, expected);
    assert!(!cw.slag.iter().any(|s| matches!(
        s.reason,
        SlagReason::ReadTargetNotInClosure | SlagReason::ReadTargetNotInFile
    )));
    assert_eq!(cw.coverage.closure_files, 16);
}

/// Each formerly unresolved read resolves to the file that declares it, by
/// Odoo's precedence: the model's own class attribute `_sequence_index`
/// (`"journal_id"`) wins over `sequence.mixin`'s `False`.
#[test]
fn reads_resolve_to_the_declaring_file() {
    let cw = with(&committed_closure());
    for (read, kind, file) in [
        (
            "payment_ids",
            ReadKind::ExtensionField,
            Some("addons/account/models/account_payment.py"),
        ),
        (
            "access_token",
            ReadKind::InheritedField,
            Some("addons/portal/models/portal_mixin.py"),
        ),
        (
            "message_post",
            ReadKind::InheritedMethod,
            Some("addons/mail/models/mail_thread.py"),
        ),
        (
            "_get_html_link",
            ReadKind::InheritedMethod,
            Some("addons/mail/models/models.py"),
        ),
        (
            "_get_last_sequence",
            ReadKind::InheritedMethod,
            Some("addons/account/models/sequence_mixin.py"),
        ),
        (
            "_sequence_index",
            ReadKind::ClassAttribute,
            Some(SOURCE_FILE),
        ),
        (
            "message_main_attachment_id.mimetype",
            ReadKind::RelationPath,
            Some("addons/mail/models/mail_thread_main_attachment.py"),
        ),
        ("_check_company_domain", ReadKind::OrmApi, None),
        ("currency_id", ReadKind::Field, None),
        ("_post", ReadKind::OwnMethod, None),
    ] {
        let c = cw.classify_read(read);
        assert_eq!((c.kind, c.declared_in.as_deref()), (kind, file), "{read}");
    }
}

/// What the closure does not declare stays unresolved and is slag. FAILS IF
/// a name is resolved by something other than a harvested declaration: with
/// `addons/mail/models/mail_thread.py` cut from the closure, `message_post`
/// is unresolved again, as `ReadTargetNotInClosure` slag.
#[test]
fn a_name_without_a_harvested_declaration_stays_unresolved() {
    let mut c = committed_closure();
    c.files
        .retain(|f| f.path != "addons/mail/models/mail_thread.py");
    let cw = with(&c);
    assert_eq!(cw.classify_read("message_post").kind, ReadKind::Unresolved);
    // portal's extension of mail.thread still declares its own methods.
    assert_eq!(
        cw.classify_read("_notify_get_action_link").kind,
        ReadKind::Unresolved
    );
    let slag = cw
        .slag
        .iter()
        .find(|s| s.subject == "account_move reads message_post")
        .expect("slag");
    assert_eq!(slag.reason, SlagReason::ReadTargetNotInClosure);
    // `_post` and `_autopost_bill` read it.
    assert_eq!(slag.near_miss.len(), 2);
}

/// A base reached only by `_inherits` delegates fields and no methods.
/// FAILS IF a delegated base's methods are treated as inherited.
#[test]
fn a_delegated_base_lends_fields_but_not_methods() {
    let mut c = committed_closure();
    for f in &mut c.files {
        for m in &mut f.models {
            if m.model == "sequence_mixin" {
                m.role = Role::DelegatedBase;
            }
        }
    }
    let cw = with(&c);
    assert_eq!(
        cw.classify_read("sequence_number").kind,
        ReadKind::InheritedField
    );
    assert_eq!(
        cw.classify_read("_get_last_sequence").kind,
        ReadKind::Unresolved
    );
}

/// The model's class body witnesses each base's declaration kind: all six
/// come from `_inherit`, so no inheritance edge stays unknown. Without the
/// closure the same edges are unknown.
#[test]
fn the_class_body_witnesses_every_inheritance_kind() {
    let c = committed_closure();
    let cw = with(&c);
    assert_eq!(cw.inherit_edges.len(), 6);
    assert!(cw
        .inherit_edges
        .iter()
        .all(|e| e.kind == InheritKind::Inherit));
    assert!(!cw
        .slag
        .iter()
        .any(|s| s.reason == SlagReason::InheritKindNotWitnessed));
    let without = crosswalk(&pinned_ore::committed().unwrap(), MODEL, &BTreeMap::new()).unwrap();
    assert!(without
        .inherit_edges
        .iter()
        .all(|e| e.kind == InheritKind::Unknown));

    let mut delegating = c.clone();
    delegating.primary.inherit.retain(|b| b != "portal_mixin");
    delegating.primary.inherits.push("portal_mixin".into());
    assert_eq!(
        delegating.inherit_witness().get("portal_mixin"),
        Some(&InheritKind::Inherits)
    );
}

/// The model's rows are its own file's fields, as in zammad-rs: fields from
/// other files resolve reads and are counted, not added as rows.
#[test]
fn closure_fields_resolve_reads_but_are_not_rows() {
    let cw = with(&committed_closure());
    assert_eq!(cw.facts.len(), 143);
    assert_eq!(cw.coverage.closure_fields_not_rows, 29);
    assert!(!cw.facts.iter().any(|f| f.field == "access_token"));
}

/// Within a role the nearest declaration comes first, then the one of the
/// latest-loaded addon. FAILS IF declarations are ordered by path: both cases
/// below sort the overridden declaration first by path.
#[test]
fn an_override_is_the_first_declaration() {
    let c = committed_closure();
    // mail_thread_main_attachment (1 hop) overrides mail_thread (2 hops).
    assert_eq!(
        c.declarations("_thread_to_store")[0].path,
        "addons/mail/models/mail_thread_main_attachment.py"
    );
    // portal (load rank 6) extends mail.thread after mail (rank 4).
    assert_eq!(
        c.declarations("_get_allowed_access_params")[0].path,
        "addons/portal/models/mail_thread.py"
    );
}

/// Rendering uses the closure it is given, not the committed one. FAILS IF
/// `render_with` ignores its closure argument.
#[test]
fn proposals_render_with_the_given_closure() {
    let mut cut = committed_closure();
    cut.files
        .retain(|f| f.path != "addons/mail/models/mail_thread.py");
    let cut = serde_json::to_string(&cut).unwrap();
    let given = od_ontology::odoo_class_proposals::render_with(
        pinned_ore::ORE_NDJSON,
        pinned_ore::ORE_PROVENANCE,
        &cut,
    )
    .unwrap();
    let committed = od_ontology::odoo_class_proposals::render(
        pinned_ore::ORE_NDJSON,
        pinned_ore::ORE_PROVENANCE,
    )
    .unwrap();
    assert!(given.contains("\"subject\": \"account_move reads message_post\""));
    assert!(!committed.contains("\"subject\": \"account_move reads message_post\""));
}

/// A path through a scalar field is a read of that field; a path through a
/// relation stays a relation path. Both shapes, so a rule that reduced every
/// path to its head would fail the second line.
#[test]
fn a_value_method_on_a_scalar_is_the_field_and_a_relation_hop_is_not() {
    let cw = with(&committed_closure());
    let scalar = cw.classify_read("name.replace");
    assert_eq!(
        (scalar.kind, scalar.target.as_str()),
        (ReadKind::Field, "name")
    );
    let hop = cw.classify_read("line_ids.balance");
    assert_eq!(
        (hop.kind, hop.target.as_str()),
        (ReadKind::RelationPath, "line_ids.balance")
    );
}
