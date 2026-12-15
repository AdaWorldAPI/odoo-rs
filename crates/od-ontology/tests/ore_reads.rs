//! The read classification of the `account.move` crosswalk, cross-checked
//! against the ore it partitions, the slag it feeds, and the calls ruff
//! resolves (`Function::self_calls`, the edges a codegraph would draw).

use std::collections::{BTreeMap, BTreeSet};

use od_ontology::ore_crosswalk::{crosswalk, OreCrosswalk, ReadKind, SlagReason};
use od_ontology::pinned_ore::{self, SOURCE_FILE};

const MODEL: &str = "account_move";

fn committed() -> OreCrosswalk {
    crosswalk(&pinned_ore::committed().unwrap(), MODEL, &BTreeMap::new()).unwrap()
}

/// Every `reads_field` triple of a method of the model gets exactly one kind,
/// and the kinds add up to all of them. FAILS IF a read is dropped, counted
/// twice, or a kind's count moves without being read.
#[test]
fn every_read_of_the_ore_has_exactly_one_kind() {
    let ore = pinned_ore::committed().unwrap();
    let cw = committed();
    let in_ore = ore.iter().filter(|t| t.p == "reads_field").count();
    assert_eq!(cw.coverage.reads_field, in_ore);
    assert_eq!(cw.coverage.reads_by_kind.values().sum::<usize>(), in_ore);
    let per_method: usize = cw
        .method_reads
        .iter()
        .map(|m| {
            m.reads
                .iter()
                .map(|r| (r.read.as_str(), r.kind))
                .collect::<BTreeSet<_>>()
                .len()
        })
        .sum();
    assert_eq!(per_method, in_ore, "one classified read per triple");
    // Pinned at Odoo 9cd6f090, ruff 4653ce68. `name.replace` is the Char
    // field `name` read, not a relation path (Field 520 -> 521, 87 -> 86).
    let expected: BTreeMap<ReadKind, usize> = [
        (ReadKind::Field, 521),
        (ReadKind::AutomaticField, 21),
        (ReadKind::RelationPath, 86),
        (ReadKind::OwnMethod, 241),
        (ReadKind::OrmApi, 303),
        (ReadKind::Unresolved, 39),
    ]
    .into_iter()
    .collect();
    assert_eq!(cw.coverage.reads_by_kind, expected);
}

/// Each kind is reached by a read that belongs to it and by no other. FAILS
/// IF the precedence changes (a declared method named like an ORM verb, such
/// as `write`, must stay the model's own method) or a path is not reduced.
#[test]
fn each_kind_is_reached_by_its_own_reads() {
    let cw = committed();
    for (read, kind, target) in [
        ("currency_id", ReadKind::Field, "currency_id"),
        ("id", ReadKind::AutomaticField, "id"),
        (
            "line_ids.balance",
            ReadKind::RelationPath,
            "line_ids.balance",
        ),
        ("line_ids.mapped", ReadKind::Field, "line_ids"),
        ("line_ids.filtered", ReadKind::Field, "line_ids"),
        ("create_uid.name", ReadKind::RelationPath, "create_uid.name"),
        ("_post", ReadKind::OwnMethod, "_post"),
        ("write", ReadKind::OwnMethod, "write"),
        ("mapped", ReadKind::OrmApi, "mapped"),
        ("env", ReadKind::OrmApi, "env"),
        ("env.user", ReadKind::OrmApi, "env.user"),
        ("message_post", ReadKind::Unresolved, "message_post"),
        (
            "message_main_attachment_id.name",
            ReadKind::Unresolved,
            "message_main_attachment_id.name",
        ),
    ] {
        let c = cw.classify_read(read);
        assert_eq!((c.kind, c.target.as_str()), (kind, target), "{read}");
    }
}

/// A DT64 conversion keeps field, automatic-field, relation-path and
/// unresolved reads and sets aside method and ORM names, losing none. FAILS
/// IF an unresolved name is set aside (it would turn "the ore cannot say" into
/// "not a field") or a field read is set aside.
#[test]
fn field_reads_set_aside_only_method_and_orm_names() {
    let cw = committed();
    let reads: Vec<String> = [
        "currency_id",
        "id",
        "line_ids.balance",
        "line_ids.mapped",
        "_post",
        "env",
        "message_post",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    let (kept, aside) = cw.field_reads(&reads);
    assert_eq!(
        kept,
        [
            "currency_id",
            "id",
            "line_ids.balance",
            "line_ids",
            "message_post"
        ]
    );
    let aside: Vec<(&str, ReadKind)> = aside.iter().map(|c| (c.read.as_str(), c.kind)).collect();
    assert_eq!(
        aside,
        [("_post", ReadKind::OwnMethod), ("env", ReadKind::OrmApi)]
    );
}

/// The slag agrees with the classification: the posting call ruff did not
/// emit is an own-method read, every unresolved target is one slag entry that
/// lists each of its reads, and the own-method reads are one model-level
/// entry with their count.
#[test]
fn the_slag_and_the_read_kinds_agree() {
    let cw = committed();
    let call = cw
        .slag
        .iter()
        .find(|s| s.reason == SlagReason::CallNotEmitted)
        .expect("action_post -> _post is still slag");
    assert_eq!(
        call.near_miss,
        ["odoo:account_move.action_post reads_field odoo:account_move._post"]
    );
    let near = call.near_miss[0].rsplit('.').next().unwrap();
    assert_eq!(cw.classify_read(near).kind, ReadKind::OwnMethod);

    let unresolved: BTreeMap<String, usize> = cw
        .method_reads
        .iter()
        .flat_map(|m| m.reads.iter())
        .filter(|r| r.kind == ReadKind::Unresolved)
        .fold(BTreeMap::new(), |mut acc, r| {
            *acc.entry(r.target.clone()).or_default() += 1;
            acc
        });
    let slag: BTreeMap<String, usize> = cw
        .slag
        .iter()
        .filter(|s| s.reason == SlagReason::ReadTargetNotInFile)
        .map(|s| {
            let target = s.subject.strip_prefix("account_move reads ").unwrap();
            (target.to_string(), s.near_miss.len())
        })
        .collect();
    assert_eq!(slag, unresolved);
    assert_eq!(slag.len(), 30);
    assert_eq!(slag.values().sum::<usize>(), 39);

    let own = cw
        .slag
        .iter()
        .filter(|s| s.reason == SlagReason::SelfCallNotExpanded)
        .collect::<Vec<_>>();
    assert_eq!(own.len(), 1);
    assert!(own[0].detail.starts_with("241 reads_field triples"));
}

/// Every call ruff resolves to a method of the class body
/// (`Function::self_calls`, the edges a codegraph would draw as resolved
/// calls) is an own-method read of the caller in the crosswalk. Needs
/// `ODOO_SRC`: the ore does not carry `self_calls`.
#[test]
fn every_resolved_self_call_is_an_own_method_read() {
    let Ok(src) = std::env::var("ODOO_SRC") else {
        assert!(
            std::env::var("REQUIRE_SOURCES").as_deref() != Ok("1"),
            "REQUIRE_SOURCES=1 but ODOO_SRC is not set"
        );
        eprintln!("SKIP: ODOO_SRC not set");
        return;
    };
    let source = std::fs::read_to_string(std::path::Path::new(&src).join(SOURCE_FILE)).unwrap();
    let graph = ruff_python_spo::extract_from_source(&source);
    let model = graph
        .models
        .iter()
        .find(|m| m.name == MODEL)
        .expect("account_move");
    let methods: BTreeSet<&str> = model.functions.iter().map(|f| f.name.as_str()).collect();
    let cw = committed();
    let own: BTreeSet<(&str, &str)> = cw
        .method_reads
        .iter()
        .flat_map(|m| {
            m.reads
                .iter()
                .filter(|r| r.kind == ReadKind::OwnMethod)
                .map(move |r| (m.method.as_str(), r.target.as_str()))
        })
        .collect();
    let calls: BTreeSet<(&str, &str)> = model
        .functions
        .iter()
        .flat_map(|f| {
            f.self_calls
                .iter()
                .filter(|c| methods.contains(c.as_str()))
                .map(move |c| (f.name.as_str(), c.as_str()))
        })
        .collect();
    let missing: Vec<_> = calls.difference(&own).collect();
    assert!(
        missing.is_empty(),
        "resolved calls with no own-method read: {missing:?}"
    );
    // Own-method reads without a resolved call are loads that are not calls on
    // the own recordset (a method passed as a value, or called on a chained
    // receiver such as `self.filtered(...)._post()`).
    assert_eq!((calls.len(), own.len()), (233, 241));
}
