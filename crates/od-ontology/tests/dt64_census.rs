//! DT64 census of `account.move`: every `ActionDef` `compile_source` lifts from
//! the pinned source, registered through OGAR's converter
//! (`ogar_action_handler::dt64::register_defs_with_arms`) as a method at
//! `account_move :: F###` in a lance-graph DT64 `BindStore`.
//!
//! The left half is the class Odoo's port gives `account_move`
//! (`od_ontology::concept_classid`, `0x0202`, canon `commercial_document`),
//! in a scratch store. OGAR keeps `commercial_document` free of capabilities
//! (`capability_registry::commercial_document_still_answers_no_capabilities`),
//! so this census does not settle which class Odoo's behaviour lands on; the
//! field basis, and so every conversion verdict, is the same for any left
//! half that reads `account_move`'s fields. Odoo's methods are not in OGAR's canonical arm
//! ledger; each identity takes its consumer arm from the committed,
//! append-only ledger `data/account_move.arms.tsv`
//! ([`od_ontology::behaviour_arms`]), never from its position here.
//!
//! The defs come from the pinned source committed in this crate
//! ([`od_ontology::behaviour_ledger::PINNED_SOURCE`], sha256-checked against
//! the ore provenance), so the census runs on every build.
//!
//! The census registers what converts and names every refusal; it asserts the
//! counts so a change in ruff, OGAR or the converter shows up here.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use lance_graph_contract::class_view::{ClassId, ClassView};
use lance_graph_dt64::{BindStore, SchemaRev};
use od_ontology::behaviour_arms;
use od_ontology::behaviour_ledger::PINNED_SOURCE;
use od_ontology::codebook::Codebook;
use od_ontology::codebook_page::{
    CodebookPage, DeclaredRelations, GraphReadings, ACCOUNT_MOVE_GRAPHS,
};
use od_ontology::compile_source;
use od_ontology::pinned_ore;
use ogar_action_handler::dt64::{
    register_defs_with_arms, ConsumerClasses, ConvertRefusal, TableOutcome,
};
use ogar_vocab::{ActionDef, KausalSpec};

const ACCOUNT_MOVE: ClassId = 0x0202;

/// Odoo's port as the consumer class mapping (`account_move` -> `0x0202`).
struct OdooPortClasses;

impl ConsumerClasses for OdooPortClasses {
    fn class_of(&self, concept: &str) -> Option<u16> {
        od_ontology::concept_classid(concept)
    }
}

/// `account_move`'s field basis: codebook page 1 (`account_move.field`), so a
/// DT64 position is the field's codebook code, the same number the kiosk and
/// RBAC use. Page-2 fields are not in it: they are the second graph
/// (`account_move_census_on_the_second_graph`).
fn page_1() -> CodebookPage {
    CodebookPage::new(
        &codebook(),
        &CENSUS.fields,
        "odoo:account_move",
        ACCOUNT_MOVE,
        PAGE_1,
    )
}

fn codebook() -> Codebook {
    Codebook::from_tsv(include_str!("../../../data/codebook.tsv")).unwrap()
}

const PAGE_1: &str = "account_move.field";

/// [`defs`], under the name the split test uses for the unreduced defs.
fn super_defs() -> Vec<ActionDef> {
    defs()
}

/// The `ActionDef`s of `account_move` from the committed pinned source.
fn defs() -> Vec<ActionDef> {
    let class = compile_source(PINNED_SOURCE)
        .into_iter()
        .find(|c| {
            c.actions
                .first()
                .is_some_and(|a| a.object_class == "account_move")
        })
        .expect("account_move compiles");
    class.actions
}

/// Whether `name` is a field the census admits that the codebook places on
/// a field page other than page 1. A dotted name is a path, never this.
fn on_another_page(name: &str) -> bool {
    !name.contains('.')
        && CENSUS
            .fields
            .get(name)
            .is_some_and(|f| f.standing() == od_ontology::field_census::Standing::Admitted)
        && CODEBOOK
            .code_of(&format!("odoo:account_move.{name}"))
            .is_some_and(|(page, _)| page != PAGE_1)
}

static CENSUS: LazyLock<od_ontology::field_census::Census> =
    LazyLock::new(od_ontology::field_census::census);
static CODEBOOK: LazyLock<Codebook> = LazyLock::new(codebook);

/// A refusal's bucket: the converter's variant, and for an unknown field
/// whether the name is one of the class's own methods or a field on another
/// codebook page.
fn bucket(r: &ConvertRefusal, methods: &[String]) -> String {
    match r {
        ConvertRefusal::UnknownField { role, name } => {
            let kind = if methods.iter().any(|m| m == name) {
                "a method of the class"
            } else if on_another_page(name) {
                "a field on another page"
            } else if name.contains('.') {
                "a relation path"
            } else {
                "another name"
            };
            format!("UnknownField {role:?}: {kind}")
        }
        ConvertRefusal::UnportedGuard { kausal } => {
            format!("UnportedGuard {}", kausal.split(':').next().unwrap_or(""))
        }
        other => format!("{other:?}"),
    }
}

#[test]
fn account_move_census_through_the_dt64_converter() {
    let defs = defs();
    let view = page_1();
    let positions = view.fields(ACCOUNT_MOVE);
    let fields = positions
        .iter()
        .filter(|f| !f.label.starts_with('#'))
        .count();
    eprintln!("page 1: {} positions, {fields} fields", positions.len());
    let mut store = BindStore::new();
    let outcome = register_defs_with_arms(
        &mut store,
        &view,
        &OdooPortClasses,
        &behaviour_arms::arms(),
        "odoo account_move",
        &defs,
        SchemaRev(1),
    )
    .expect("the table is accepted");

    let methods: Vec<String> = defs.iter().map(|d| d.predicate.clone()).collect();
    let mut buckets: BTreeMap<String, usize> = BTreeMap::new();
    let mut registered = Vec::new();
    for row in &outcome.rows {
        match &row.result {
            Ok(r) => registered.push(r),
            Err(e) => *buckets.entry(bucket(e, &methods)).or_default() += 1,
        }
    }
    eprintln!("defs {} registered {}", defs.len(), registered.len());
    for (b, n) in &buckets {
        eprintln!("  refused {n:>4}  {b}");
    }
    for r in registered.iter().take(10) {
        eprintln!("  registered {:#010x} {}", r.behaviour, r.capability);
    }
    let mut other: BTreeMap<String, usize> = BTreeMap::new();
    for row in &outcome.rows {
        match &row.result {
            Err(ConvertRefusal::UnknownField { name, .. })
                if !methods.contains(name) && !name.contains('.') =>
            {
                *other.entry(name.clone()).or_default() += 1;
            }
            _ => {}
        }
        if ["action_post", "_post", "create", "_check_balanced"].contains(&row.predicate.as_str()) {
            eprintln!(
                "  {} -> {:?}",
                row.predicate,
                row.result
                    .as_ref()
                    .map(|r| format!("{:#010x}", r.behaviour))
            );
        }
    }
    let mut other: Vec<_> = other.into_iter().collect();
    other.sort_by_key(|o| std::cmp::Reverse(o.1));
    eprintln!("  other names: {:?}", &other[..other.len().min(15)]);
    assert_eq!(outcome.rows.len(), defs.len());
    assert!(registered
        .iter()
        .all(|r| r.on == ACCOUNT_MOVE && r.arm >= 0xF800));
    // Pinned at Odoo 9cd6f090, ruff ad0f825b, OGAR main of 2026-12-13. A change
    // in any of them changes these numbers and must be read, not re-pinned blind.
    // ruff ad0f825b (stale recordset bindings fixed) moved two methods from
    // registered to `Reads: a relation path`: `_get_reconciled_amls` and
    // `open_payments` read through a relation alias they had lost before.
    //
    // Re-pinned when the basis became codebook page 1 (`CodebookPage`): the
    // ore-order basis registered 83, but its positions were not the codes the
    // kiosk and RBAC use. On page 1, 42 depends paths and 26 reads name a
    // field the codebook placed on page 2, which is a graph of its own since
    // (`commercial_document_ext`, EXO-619; the census over both is below).
    //
    // OGAR #443 (EXO-635): @api.onchange and @api.constrains are field
    // triggers, no longer UnportedGuard. Without the crosswalk none of the 20
    // registers: 9 name a page-2 field in their trigger paths, the rest are
    // refused on a read (page 2, an own method, another name).
    assert_eq!((defs.len(), registered.len()), (360, 60));
    let expected: BTreeMap<String, usize> = [
        ("UnknownField ConstrainsPath: a field on another page", 2),
        ("UnknownField DependsPath: a field on another page", 42),
        ("UnknownField DependsPath: a relation path", 11),
        ("UnknownField OnchangePath: a field on another page", 7),
        ("UnknownField Reads: a field on another page", 31),
        ("UnknownField Reads: a method of the class", 54),
        ("UnknownField Reads: another name", 153),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    assert_eq!(buckets, expected);
    // Every posting-path method is refused on a read that is not a field.
    for name in ["action_post", "_post", "create", "_check_balanced"] {
        let row = outcome.rows.iter().find(|r| r.predicate == name).unwrap();
        assert!(
            matches!(row.result, Err(ConvertRefusal::UnknownField { .. })),
            "{name}: {:?}",
            row.result
        );
    }
}

/// The crosswalk census (see [`account_move_census_with_crosswalk_reads`]):
/// the defs with their reads reduced to field reads, the outcome, and how
/// many reads were set aside.
fn crosswalk_census() -> (Vec<ActionDef>, TableOutcome, usize) {
    let mut defs = defs();
    let closure = od_ontology::closure::committed().unwrap();
    let cw = od_ontology::ore_crosswalk::crosswalk_with_closure(
        &pinned_ore::committed().unwrap(),
        "account_move",
        &closure,
    )
    .unwrap();
    let mut set_aside = 0;
    for d in &mut defs {
        let (kept, aside) = cw.field_reads(&d.reads);
        set_aside += aside.len();
        d.reads = kept;
    }
    // The automatic and closure fields are not added here: the census admits
    // them and the codebook places them (G1b), so the page view holds the ones
    // on page 1 and a read of one on page 2 is refused as such.
    let view = page_1();
    let mut store = BindStore::new();
    let outcome = register_defs_with_arms(
        &mut store,
        &view,
        &OdooPortClasses,
        &behaviour_arms::arms(),
        "odoo account_move",
        &defs,
        SchemaRev(1),
    )
    .expect("the table is accepted");
    (defs, outcome, set_aside)
}

/// The same census after the crosswalk's read classification with the
/// model's closure: each def's reads are reduced to the ones that name a
/// field (`field_reads`), and the field basis adds the automatic fields every
/// model has and the fields the model has from other files. Method, class
/// attribute and ORM reads are set aside, never dropped; an unresolved read is
/// kept, so the def is still refused on it.
#[test]
fn account_move_census_with_crosswalk_reads() {
    let (defs, outcome, set_aside) = crosswalk_census();
    let cw = od_ontology::ore_crosswalk::crosswalk_with_closure(
        &pinned_ore::committed().unwrap(),
        "account_move",
        &od_ontology::closure::committed().unwrap(),
    )
    .unwrap();
    let methods: Vec<String> = defs.iter().map(|d| d.predicate.clone()).collect();
    let mut buckets: BTreeMap<String, usize> = BTreeMap::new();
    let mut registered = Vec::new();
    for row in &outcome.rows {
        match &row.result {
            Ok(r) => registered.push(r),
            Err(e) => *buckets.entry(bucket(e, &methods)).or_default() += 1,
        }
    }
    eprintln!("set aside {set_aside}; registered {}", registered.len());
    for (b, n) in &buckets {
        eprintln!("  refused {n:>4}  {b}");
    }
    // Pinned at Odoo 9cd6f090, ruff 4653ce68, OGAR main of 2026-12-13, against
    // the plain census's (360, 83): the "a method of the class" bucket (77)
    // is gone, and with the closure every read is placed, so no def is
    // refused on "another name" (160 without classification, 18 with it but
    // without the closure). Two defs that were refused on an unplaced name
    // now reach a relation path through an inherited field. Two more method
    // reads are set aside since ruff keeps the own recordset across a set
    // operation (`(draft_moves - other)._post()`, `to_post.write`).
    //
    // Re-pinned on codebook page 1 (was 300 on the ore-order basis with the
    // automatic and closure fields appended): 137 defs touch a field on page
    // 2, the largest block, which this basis alone does not have (EXO-619: page
    // 2 is a graph of its own). One read names a field the
    // ore declares but the codebook has not positioned.
    //
    // OGAR #443 (EXO-635): the 20 onchange/constrains defs bind as field
    // triggers. 5 register (189 -> 194); 9 name a page-2 field in their
    // trigger paths (2 constrains, 7 onchange) and 6 more in their reads.
    assert_eq!(set_aside, 575);
    assert_eq!((defs.len(), registered.len()), (360, 194));
    let expected: BTreeMap<String, usize> = [
        ("UnknownField ConstrainsPath: a field on another page", 2),
        ("UnknownField DependsPath: a field on another page", 42),
        ("UnknownField DependsPath: a relation path", 11),
        ("UnknownField OnchangePath: a field on another page", 7),
        ("UnknownField Reads: a field on another page", 102),
        ("UnknownField Reads: a relation path", 2),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    assert_eq!(buckets, expected);
    // Every "another name" refusal is a read the crosswalk could not place
    // (slag there) or a closure field the codebook has not positioned: nothing
    // set aside comes back as a refusal, and nothing unresolved is let through.
    let unresolved: Vec<String> = cw
        .slag
        .iter()
        .filter(|s| s.reason == od_ontology::ore_crosswalk::SlagReason::ReadTargetNotInClosure)
        .map(|s| {
            s.subject
                .trim_start_matches("account_move reads ")
                .to_string()
        })
        .collect();
    for row in &outcome.rows {
        if let Err(ConvertRefusal::UnknownField { role, name }) = &row.result {
            if format!("{role:?}") == "Reads" && !name.contains('.') && !on_another_page(name) {
                let unpositioned = CODEBOOK
                    .code_of(&format!("odoo:account_move.{name}"))
                    .is_none();
                assert!(
                    unresolved.contains(name) || unpositioned,
                    "{}: {name}",
                    row.predicate
                );
            }
        }
    }
    // The posting entry and the balance check convert. `_post` is refused on
    // its first page-2 read, `quick_edit_mode` (its relation path
    // `line_ids.matched_debit_ids` comes later in its reads).
    for name in ["action_post", "create", "_check_balanced"] {
        let row = outcome.rows.iter().find(|r| r.predicate == name).unwrap();
        assert!(row.result.is_ok(), "{name}: {:?}", row.result);
    }
    let post = outcome
        .rows
        .iter()
        .find(|r| r.predicate == "_post")
        .unwrap();
    assert!(
        matches!(&post.result, Err(ConvertRefusal::UnknownField { name, .. }) if name == "quick_edit_mode"),
        "{:?}",
        post.result
    );
}

/// `account_move` read as its second graph: the consumer class is
/// `commercial_document_ext` and the basis is codebook page 2.
struct SecondGraphClasses;

impl ConsumerClasses for SecondGraphClasses {
    fn class_of(&self, concept: &str) -> Option<u16> {
        (concept == "account_move").then_some(ACCOUNT_MOVE_GRAPHS[1].1)
    }
}

/// The crosswalk census on the second graph. A def whose triggers and field
/// reads all sit on page 2 registers at `commercial_document_ext :: F###`,
/// with the arm the ledger gives its identity (the same arm as on the first
/// graph: the arm belongs to the behaviour, the left half to the graph). A def
/// that also names a page-1 field is refused here as it is refused there for
/// its page-2 field: it reads two classes, which no single binding holds
/// (EXO-634). Of the 113 on neither graph, 84 are refused by each graph for a
/// field of the other and 29 for a relation path by at least one.
#[test]
fn account_move_census_on_the_second_graph() {
    let (page, ext) = ACCOUNT_MOVE_GRAPHS[1];
    let (first, _, _) = crosswalk_census();
    let on_first: std::collections::BTreeSet<String> = {
        let (_, outcome, _) = crosswalk_census();
        outcome
            .rows
            .iter()
            .filter(|r| r.result.is_ok())
            .map(|r| r.predicate.clone())
            .collect()
    };
    let view = CodebookPage::new(&codebook(), &CENSUS.fields, "odoo:account_move", ext, page);
    let mut store = BindStore::new();
    let outcome = register_defs_with_arms(
        &mut store,
        &view,
        &SecondGraphClasses,
        &behaviour_arms::arms(),
        "odoo account_move, second graph",
        &first,
        SchemaRev(1),
    )
    .expect("the table is accepted");
    let registered: Vec<_> = outcome
        .rows
        .iter()
        .filter_map(|r| r.result.as_ref().ok())
        .collect();
    assert!(registered.iter().all(|r| r.on == ext && r.arm >= 0xF800));
    let on_second: std::collections::BTreeSet<String> =
        registered.iter().map(|r| r.capability.clone()).collect();
    // A def with no field read and no trigger registers on any graph; those
    // are counted once, on the first. What the second graph adds is the defs
    // the first refused.
    let both: Vec<&String> = on_second.intersection(&on_first).collect();
    let added: Vec<&String> = on_second.difference(&on_first).collect();
    let neither = first.len() - on_first.len() - added.len();
    eprintln!(
        "second graph: registered {} (also on the first {}, added {}), on neither {neither}",
        on_second.len(),
        both.len(),
        added.len()
    );
    eprintln!("  added: {added:?}");
    assert_eq!(
        (on_first.len(), both.len(), added.len(), neither),
        SECOND_GRAPH
    );
    // Why the rest is on neither: by the refusal each graph gives. "Another
    // page" on both means the def names fields of both graphs.
    let (_, first_outcome, _) = crosswalk_census();
    let methods: Vec<String> = first.iter().map(|d| d.predicate.clone()).collect();
    // A field of the class the refusing view does not hold is on the other
    // graph, whichever of the two views refused it.
    let kind = |r: &ConvertRefusal| match r {
        ConvertRefusal::UnknownField { name, .. } if name.contains('.') => "relation path",
        ConvertRefusal::UnknownField { name, .. }
            if !methods.contains(name)
                && CODEBOOK
                    .code_of(&format!("odoo:account_move.{name}"))
                    .is_some() =>
        {
            "other graph"
        }
        _ => "another name",
    };
    let mut why: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for (a, b) in first_outcome.rows.iter().zip(&outcome.rows) {
        assert_eq!(a.predicate, b.predicate);
        if let (Err(x), Err(y)) = (&a.result, &b.result) {
            *why.entry((kind(x), kind(y))).or_default() += 1;
        }
    }
    eprintln!("  on neither, (first graph, second graph): {why:?}");
    let expected: BTreeMap<(&str, &str), usize> = NEITHER.iter().copied().collect();
    assert_eq!(why, expected);
    // Every def both graphs take reads no field at all.
    for d in &first {
        if both.contains(&&d.predicate) {
            assert!(d.reads.is_empty(), "{}: {:?}", d.predicate, d.reads);
        }
    }
}

/// The field names a def binds: its reads, and the paths of its trigger or
/// guard.
fn names_of(d: &ActionDef) -> Vec<String> {
    let mut names = d.reads.clone();
    match &d.kausal {
        Some(
            KausalSpec::Depends { paths }
            | KausalSpec::Constrains { paths }
            | KausalSpec::Onchange { paths },
        ) => names.extend(paths.iter().cloned()),
        Some(KausalSpec::StateGuard { guard_field, .. }) => names.push(guard_field.clone()),
        _ => {}
    }
    names
}

/// With a declared reading for each def that names fields of both graphs
/// (OGAR #451: the consumer's own lens reading is the behaviour's basis), the
/// defs the two graphs each refused for a field of the other register on the
/// first graph. What stays refused names a relation path or an unplaced name.
///
/// 73 readings are declared and 267 defs register on the first graph (194
/// without readings). With the 53 that register on the second graph
/// (`account_move_census_on_the_second_graph`), 320 of 360 have a DO address.
#[test]
fn account_move_census_with_readings_across_the_two_graphs() {
    let (defs, plain, _) = crosswalk_census();
    let pages: Vec<CodebookPage> = ACCOUNT_MOVE_GRAPHS
        .iter()
        .map(|&(page, class)| {
            CodebookPage::new(
                &codebook(),
                &CENSUS.fields,
                "odoo:account_move",
                class,
                page,
            )
        })
        .collect();
    let arms = behaviour_arms::arms();
    let mut view = GraphReadings::new(pages);
    let mut declared = 0;
    for d in &defs {
        let arm = arms.arm_of(&d.identity).expect("every def has an arm");
        let behaviour = (u32::from(ACCOUNT_MOVE) << 16) | u32::from(arm);
        if view.declare(behaviour, &names_of(d)) {
            declared += 1;
        }
    }
    let mut store = BindStore::new();
    let outcome = register_defs_with_arms(
        &mut store,
        &view,
        &OdooPortClasses,
        &arms,
        "odoo account_move, with readings",
        &defs,
        SchemaRev(1),
    )
    .expect("the table is accepted");
    let ok = |o: &TableOutcome| o.rows.iter().filter(|r| r.result.is_ok()).count();
    let methods: Vec<String> = defs.iter().map(|d| d.predicate.clone()).collect();
    let mut left: BTreeMap<String, usize> = BTreeMap::new();
    for (row, d) in outcome.rows.iter().zip(&defs) {
        match &row.result {
            // A def with a reading binds positions of that reading: every
            // name it has is there, and nothing else is.
            Ok(reg) => {
                if let Some(reading) = view.reading(reg.behaviour) {
                    let mut names = names_of(d);
                    names.sort();
                    names.dedup();
                    assert_eq!(reading.len(), names.len(), "{}", d.predicate);
                    assert!(names.iter().all(|n| reading.iter().any(|f| &f.label == n)));
                }
            }
            Err(e) => *left.entry(bucket(e, &methods)).or_default() += 1,
        }
    }
    eprintln!(
        "readings declared {declared}; registered {} (plain {}); left {left:?}",
        ok(&outcome),
        ok(&plain)
    );
    assert_eq!((declared, ok(&plain), ok(&outcome)), WITH_READINGS);
    // No def the plain census registered is lost.
    for (a, b) in plain.rows.iter().zip(&outcome.rows) {
        assert!(a.result.is_err() || b.result.is_ok(), "{}", a.predicate);
    }
}

/// `(readings declared, registered on the first graph alone, with readings)`.
const WITH_READINGS: (usize, usize, usize) = (73, 194, 267);

/// The relations the harvests declare: the pinned ore for `account.move`
/// and the slice corpus for the models its relations reach.
fn declared_relations() -> DeclaredRelations {
    let slice =
        od_ontology::parse_ndjson(include_str!("../../../data/slice_2.spo.ndjson")).unwrap();
    let ore = pinned_ore::committed().unwrap();
    let ore: Vec<od_ontology::Triple> =
        od_ontology::parse_ndjson(&pinned_ore::to_ndjson(&ore)).unwrap();
    // What the comodels' own files declare: their fields, methods and the
    // comodels of their relations (`od-ore-harvest`, same ruff front end).
    let comodels = od_ontology::parse_ndjson(include_str!(
        "../../../data/account_move.9cd6f090.comodels.ndjson"
    ))
    .unwrap();
    let closure = od_ontology::closure::committed().unwrap();
    let bases = closure
        .files
        .iter()
        .flat_map(|f| f.models.iter())
        .filter(|d| d.model != "account_move")
        .map(|d| format!("odoo:{}", d.model))
        .collect();
    DeclaredRelations::from_triples(slice.iter().chain(&ore).chain(&comodels))
        .with_bases("odoo:account_move", bases)
        // Every model has the ORM's methods and the ones addons add to the
        // `base` model (`_get_records_action`, from web).
        .with_framework_methods(
            closure.framework.members.iter().cloned().chain(
                closure
                    .files
                    .iter()
                    .flat_map(|f| f.models.iter())
                    .filter(|d| d.model == "base")
                    .flat_map(|d| d.methods.iter().cloned()),
            ),
        )
}

/// The readings also hold declared relation paths: a path whose hops are
/// relations the harvest declares with their comodel, landing on a field the
/// codebook positions on that comodel. A path through an undeclared hop, to a
/// method, or to a model without a field page is not placed, and the def
/// stays refused on it.
///
/// 106 readings (33 through a relation), 300 defs on the first graph. The 6
/// names still unplaced here are methods called on a relation, which are
/// calls, not field reads; the registration test sets them aside
/// (`account_move_registers_on_the_generic_slot_and_the_odoo_seat`). A
/// framework field on a comodel (`line_ids.id`) and a field the comodel's
/// own harvest declares are placed.
#[test]
fn account_move_census_with_readings_through_declared_relations() {
    let (defs, plain, _) = crosswalk_census();
    let pages: Vec<CodebookPage> = ACCOUNT_MOVE_GRAPHS
        .iter()
        .map(|&(page, class)| {
            CodebookPage::new(
                &codebook(),
                &CENSUS.fields,
                "odoo:account_move",
                class,
                page,
            )
        })
        .collect();
    let arms = behaviour_arms::arms();
    let relations = declared_relations();
    let cb = codebook();
    let mut view = GraphReadings::new(pages);
    let (mut declared, mut through) = (0, 0);
    let mut unplaced: BTreeMap<String, usize> = BTreeMap::new();
    for d in &defs {
        let arm = arms.arm_of(&d.identity).expect("every def has an arm");
        let behaviour = (u32::from(ACCOUNT_MOVE) << 16) | u32::from(arm);
        let names = names_of(d);
        let related = |n: &str| relations.field_at(&cb, &CENSUS.fields, "odoo:account_move", n);
        if view.declare_with(behaviour, &names, related) {
            declared += 1;
            if names.iter().any(|n| related(n).is_some()) {
                through += 1;
            }
        }
        for n in &names {
            if view.place_of(n).is_none() && related(n).is_none() {
                *unplaced.entry(n.clone()).or_default() += 1;
            }
        }
    }
    let mut store = BindStore::new();
    let outcome = register_defs_with_arms(
        &mut store,
        &view,
        &OdooPortClasses,
        &arms,
        "odoo account_move, with relation readings",
        &defs,
        SchemaRev(1),
    )
    .expect("the table is accepted");
    let ok = |o: &TableOutcome| o.rows.iter().filter(|r| r.result.is_ok()).count();
    // A relation field in a reading is named by its comodel, never by
    // `account_move`, and its label is the path the def reads.
    for row in &outcome.rows {
        if let Ok(reg) = &row.result {
            for f in view.reading(reg.behaviour).unwrap_or(&[]) {
                assert_eq!(
                    f.label.contains('.'),
                    !f.predicate_iri.starts_with("odoo:account_move."),
                    "{}: {} as {}",
                    row.predicate,
                    f.label,
                    f.predicate_iri
                );
            }
        }
    }
    for (a, b) in plain.rows.iter().zip(&outcome.rows) {
        assert!(a.result.is_err() || b.result.is_ok(), "{}", a.predicate);
    }
    let mut top: Vec<_> = unplaced.iter().collect();
    top.sort_by_key(|x| std::cmp::Reverse(*x.1));
    eprintln!(
        "readings {declared} ({through} through a relation); registered {}; unplaced names {}: {:?}",
        ok(&outcome),
        unplaced.len(),
        &top[..top.len().min(12)]
    );
    assert_eq!(
        (declared, through, ok(&outcome), unplaced.len()),
        WITH_RELATIONS
    );
    // Not everything is let through: a path to a method is never placed.
    assert!(relations
        .field_at(
            &cb,
            &CENSUS.fields,
            "odoo:account_move",
            "line_ids._get_installments_data"
        )
        .is_none());
    assert!(relations
        .field_at(&cb, &CENSUS.fields, "odoo:account_move", "line_ids.balance")
        .is_some());
    assert!(relations
        .field_at(
            &cb,
            &CENSUS.fields,
            "odoo:account_move",
            "no_such_relation.balance"
        )
        .is_none());
    // A path that comes back to `account.move` and lands on one of its
    // methods is not a field, though the codebook positions the name on a
    // field page.
    let back = "line_ids.move_id._get_accounting_date";
    assert!(cb
        .code_of("odoo:account_move._get_accounting_date")
        .is_some_and(|(g, _)| g.starts_with("account_move.field")));
    assert!(relations
        .field_at(&cb, &CENSUS.fields, "odoo:account_move", back)
        .is_none());
    assert!(relations
        .field_at(
            &cb,
            &CENSUS.fields,
            "odoo:account_move",
            "line_ids.move_id.name"
        )
        .is_some());
}

/// `(readings declared, of them through a relation, registered on the first
/// graph, distinct names still unplaced)`.
const WITH_RELATIONS: (usize, usize, usize, usize) = (106, 33, 300, 6);

/// Where a behaviour belongs, by what it depends on.
///
/// The left side of a behaviour is `domain:slot`. A generic slot (an ERP
/// concept such as `commercial_document`) holds behaviour every ERP consumer
/// can share; the Odoo seat (`odoo_polyfill`) holds behaviour that only exists
/// in Odoo's context. The split is read from data: a def is Odoo-only when a
/// field it names is declared only by addons outside accounting (the chatter,
/// activity and portal mixins: `message_*`, `activity_*`, `access_*`), and
/// generic otherwise. Its kind is its trigger, which is also how a RAP
/// behaviour definition would state it: a `Depends` is a determination, a
/// `Constrains` a validation, an `Onchange` a determination on modify in the
/// form, and an untriggered def an action.
///
/// Generic in address is not yet generic in vocabulary: these defs still
/// carry Odoo's method and field names and Odoo's arms.
#[test]
fn account_move_behaviour_splits_into_generic_and_odoo_only() {
    let (defs, _, _) = crosswalk_census();
    let raw = super_defs();
    let closure = od_ontology::closure::committed().unwrap();
    let relations = declared_relations();
    let cb = codebook();
    let declared = &CENSUS.witnesses.declared;
    // Accounting and the master data it stands on. Everything else in the
    // closure (mail, portal, web, bus, html_editor, ...) is Odoo's platform.
    let erp_addons = ["account", "analytic", "product", "base"];
    // Methods the model has from platform mixins, by name.
    let platform_methods: std::collections::BTreeSet<&str> = closure
        .files
        .iter()
        .filter(|f| !erp_addons.contains(&f.addon.as_str()))
        .flat_map(|f| f.models.iter())
        .flat_map(|d| d.methods.iter().map(String::as_str))
        // An ORM method a mixin overrides (`create`, `write`) is still the
        // ORM's: calling it says nothing about the platform.
        .filter(|m| !closure.is_framework_member(m))
        .collect();
    let mut odoo_calls: BTreeMap<String, usize> = BTreeMap::new();
    let mut split: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    let mut odoo_fields: BTreeMap<String, usize> = BTreeMap::new();
    let (mut calls_aside, mut unplaced) = (0, 0);
    for (d, before) in defs.iter().zip(&raw) {
        assert_eq!(d.identity, before.identity);
        let kind = match &d.kausal {
            Some(KausalSpec::Depends { .. }) => "determination",
            Some(KausalSpec::Constrains { .. }) => "validation",
            Some(KausalSpec::Onchange { .. }) => "onchange",
            Some(KausalSpec::StateGuard { .. }) => "guarded action",
            _ => "action",
        };
        let mut odoo_only = false;
        let mut placed = true;
        // A read the crosswalk set aside as a method, when that method comes
        // from a platform mixin (`message_post`, `_message_log`, ...).
        for n in &before.reads {
            if !d.reads.contains(n) && platform_methods.contains(n.as_str()) {
                odoo_only = true;
                *odoo_calls.entry(n.clone()).or_default() += 1;
            }
        }
        for n in names_of(d) {
            if relations.method_at(&cb, "odoo:account_move", &n) {
                // A call through a relation, not a field read.
                calls_aside += 1;
                continue;
            }
            if n.contains('.') {
                if relations
                    .field_at(&cb, &CENSUS.fields, "odoo:account_move", &n)
                    .is_none()
                {
                    placed = false;
                }
                continue;
            }
            if CENSUS
                .fields
                .get(&n)
                .is_none_or(|f| f.standing() != od_ontology::field_census::Standing::Admitted)
            {
                placed = false;
                continue;
            }
            let addons = od_ontology::field_census::declaring_addons(&closure, declared, &n);
            if !addons.is_empty() && !addons.iter().any(|a| erp_addons.contains(&a.as_str())) {
                odoo_only = true;
                *odoo_fields.entry(n).or_default() += 1;
            }
        }
        let side = if !placed {
            unplaced += 1;
            "not placed"
        } else if odoo_only {
            "odoo only"
        } else {
            "generic"
        };
        *split.entry((side, kind)).or_default() += 1;
    }
    eprintln!("split {split:?}");
    eprintln!("calls through a relation set aside {calls_aside}; not placed {unplaced}");
    eprintln!("odoo-only fields {odoo_fields:?}");
    eprintln!("odoo-only calls {odoo_calls:?}");
    let expected: BTreeMap<(&str, &str), usize> = SPLIT.iter().copied().collect();
    assert_eq!(split, expected);
    assert_eq!(split.values().sum::<usize>(), defs.len());
    // The rule discriminates both ways: some defs are Odoo-only, most are not.
    let odoo: usize = split
        .iter()
        .filter(|((side, _), _)| *side == "odoo only")
        .map(|(_, n)| n)
        .sum();
    let generic: usize = split
        .iter()
        .filter(|((side, _), _)| *side == "generic")
        .map(|(_, n)| n)
        .sum();
    assert!(
        odoo > 0 && generic > odoo,
        "{odoo} odoo-only, {generic} generic"
    );
}

/// `((side, kind), defs)`.
const SPLIT: &[((&str, &str), usize)] = &[
    (("generic", "action"), 259),
    (("generic", "determination"), 73),
    (("generic", "onchange"), 16),
    (("generic", "validation"), 4),
    (("odoo only", "action"), 8),
];

/// Whether each def is Odoo-only, by the rule of
/// [`account_move_behaviour_splits_into_generic_and_odoo_only`]: it names a
/// field declared only by a platform addon, or calls a method the model has
/// from a platform mixin.
fn odoo_only(defs: &[ActionDef], raw: &[ActionDef]) -> Vec<bool> {
    let closure = od_ontology::closure::committed().unwrap();
    let erp_addons = ["account", "analytic", "product", "base"];
    let platform_methods: std::collections::BTreeSet<&str> = closure
        .files
        .iter()
        .filter(|f| !erp_addons.contains(&f.addon.as_str()))
        .flat_map(|f| f.models.iter())
        .flat_map(|d| d.methods.iter().map(String::as_str))
        .filter(|m| !closure.is_framework_member(m))
        .collect();
    defs.iter()
        .zip(raw)
        .map(|(d, before)| {
            before
                .reads
                .iter()
                .any(|n| !d.reads.contains(n) && platform_methods.contains(n.as_str()))
                || names_of(d).iter().any(|n| {
                    let addons = od_ontology::field_census::declaring_addons(
                        &closure,
                        &CENSUS.witnesses.declared,
                        n,
                    );
                    !addons.is_empty() && !addons.iter().any(|a| erp_addons.contains(&a.as_str()))
                })
        })
        .collect()
}

/// Odoo's seat as the left side of every def of `account_move`.
struct OdooSeat;

impl ConsumerClasses for OdooSeat {
    fn class_of(&self, concept: &str) -> Option<u16> {
        (concept == "account_move").then_some(od_ontology::class_ids::ODOO_POLYFILL)
    }
}

/// The registration the split leads to: one left side per kind of behaviour.
///
/// Generic defs register at `commercial_document :: F###`, whatever graph
/// their fields sit on: a def that names a page-2 field or a relation path
/// gets a declared reading, so no behaviour needs `commercial_document_ext`
/// as its left side (that graph is for fields, grants and rendering).
/// Odoo-only defs register at `odoo_polyfill :: F###`, the Odoo seat. The
/// seat has no fields, so each of them declares its reading of the generic
/// graphs. A def keeps the arm the ledger gives its identity on either side.
///
/// All 360 register: 352 generic and 8 Odoo-only, none refused. This is
/// registration: every name a def binds is placed. It does not say the
/// binding can be executed (how a relation field's lanes are lent is open,
/// EXO-634), nor that a generic def is stated in shared vocabulary.
#[test]
fn account_move_registers_on_the_generic_slot_and_the_odoo_seat() {
    let (defs, plain, _) = crosswalk_census();
    let seat = od_ontology::class_ids::ODOO_POLYFILL;
    let only = odoo_only(&defs, &super_defs());
    let pages: Vec<CodebookPage> = ACCOUNT_MOVE_GRAPHS
        .iter()
        .map(|&(page, class)| {
            CodebookPage::new(
                &codebook(),
                &CENSUS.fields,
                "odoo:account_move",
                class,
                page,
            )
        })
        .collect();
    let arms = behaviour_arms::arms();
    let relations = declared_relations();
    let cb = codebook();
    let related = |n: &str| relations.field_at(&cb, &CENSUS.fields, "odoo:account_move", n);
    // A field the ORM gives every model is read, not called, though the ORM's
    // member list names it beside the methods; a method of that list is a call.
    assert!(!relations.method_at(&cb, "odoo:account_move", "line_ids.id"));
    assert!(related("line_ids.id").is_some());
    assert!(relations.method_at(&cb, "odoo:account_move", "line_ids.filtered"));
    let mut view = GraphReadings::new(pages);
    let (mut generic, mut odoo) = (Vec::new(), Vec::new());
    // A read that is a method of the model a relation leads to is a call, not
    // a field read: set aside, as the crosswalk sets aside the model's own.
    let mut calls_aside = 0;
    let defs: Vec<ActionDef> = defs
        .into_iter()
        .map(|mut d| {
            let before = d.reads.len();
            d.reads
                .retain(|n| !relations.method_at(&cb, "odoo:account_move", n));
            calls_aside += before - d.reads.len();
            d
        })
        .collect();
    eprintln!("calls through a relation set aside: {calls_aside}");
    for (d, &only) in defs.iter().zip(&only) {
        let arm = u32::from(arms.arm_of(&d.identity).expect("every def has an arm"));
        if only {
            view.declare_for((u32::from(seat) << 16) | arm, &names_of(d), None, related);
            odoo.push(d.clone());
        } else {
            let behaviour = (u32::from(ACCOUNT_MOVE) << 16) | arm;
            view.declare_for(behaviour, &names_of(d), Some(0), related);
            generic.push(d.clone());
        }
    }
    let mut store = BindStore::new();
    let on_generic = register_defs_with_arms(
        &mut store,
        &view,
        &OdooPortClasses,
        &arms,
        "odoo account_move, generic",
        &generic,
        SchemaRev(1),
    )
    .expect("the generic table is accepted");
    let on_seat = register_defs_with_arms(
        &mut store,
        &view,
        &OdooSeat,
        &arms,
        "odoo account_move, Odoo seat",
        &odoo,
        SchemaRev(1),
    )
    .expect("the seat table is accepted");
    let ok = |o: &TableOutcome| o.rows.iter().filter(|r| r.result.is_ok()).count();
    for r in on_generic
        .rows
        .iter()
        .filter_map(|r| r.result.as_ref().ok())
    {
        assert_eq!(r.on, ACCOUNT_MOVE, "{}", r.capability);
    }
    for r in on_seat.rows.iter().filter_map(|r| r.result.as_ref().ok()) {
        assert_eq!(r.on, seat, "{}", r.capability);
        // The seat lends no basis: what the def binds is its own reading.
        assert!(view.reading(r.behaviour).is_some(), "{}", r.capability);
    }
    let refused: Vec<String> = on_generic
        .rows
        .iter()
        .chain(&on_seat.rows)
        .filter_map(|r| {
            r.result
                .as_ref()
                .err()
                .map(|e| format!("{}: {e:?}", r.predicate))
        })
        .collect();
    eprintln!(
        "generic {} of {}, seat {} of {}, refused {}: {refused:?}",
        ok(&on_generic),
        generic.len(),
        ok(&on_seat),
        odoo.len(),
        refused.len()
    );
    assert_eq!(
        (generic.len(), ok(&on_generic), odoo.len(), ok(&on_seat)),
        ONE_SIDE
    );
    assert_eq!(generic.len() + odoo.len(), defs.len());
    // No def the plain census registered is lost by the move.
    let now: std::collections::BTreeSet<&str> = on_generic
        .rows
        .iter()
        .chain(&on_seat.rows)
        .filter(|r| r.result.is_ok())
        .map(|r| r.predicate.as_str())
        .collect();
    for r in plain.rows.iter().filter(|r| r.result.is_ok()) {
        assert!(now.contains(r.predicate.as_str()), "{}", r.predicate);
    }
}

/// `(generic defs, of them registered, Odoo-only defs, of them registered)`.
const ONE_SIDE: (usize, usize, usize, usize) = (352, 352, 8, 8);

/// The defs on neither graph, by `(refusal on the first, refusal on the
/// second)`.
const NEITHER: &[((&str, &str), usize)] = &[
    (("other graph", "other graph"), 84),
    (("other graph", "relation path"), 16),
    (("relation path", "other graph"), 3),
    (("relation path", "relation path"), 10),
];

/// `(on the first graph, on both, added by the second, on neither)`.
const SECOND_GRAPH: (usize, usize, usize, usize) = (194, 145, 53, 113);

/// The class proposer's emitter groups read through the behaviour furnace.
/// A proposal is a group of `account_move` fields that one witness ties
/// together. For an emitter group the witness is the method producing them:
/// when that method registers, the group has a DO address,
/// `account_move :: F###`, from the committed ledger (metal); when it does
/// not, the group carries the method's refusal (slag). A group tied by what
/// its fields read has no emitter and no address.
///
/// FAILS IF an arm moves, a proposal changes, or a method's registration
/// outcome changes.
#[test]
fn class_proposals_map_onto_behaviour_arms() {
    let (_, outcome, _) = crosswalk_census();
    let proposals: serde_json::Value = serde_json::from_str(include_str!(
        "../../../data/account_move.9cd6f090.proposals.json"
    ))
    .unwrap();
    let methods: Vec<String> = outcome.rows.iter().map(|r| r.predicate.clone()).collect();
    let mut got: Vec<(String, String)> = Vec::new();
    for p in proposals["proposals"].as_array().unwrap() {
        let w = &p["witness"];
        let line = if w["feature"] == "emitter" {
            let method = w["value"].as_str().unwrap().split_once(':').unwrap().1;
            let arm = behaviour_arms::arm_of(&format!("account_move::action_def::{method}"))
                .expect("every lifted method has an arm");
            let row = outcome
                .rows
                .iter()
                .find(|r| r.predicate == method)
                .expect("the emitter is a lifted method");
            match &row.result {
                Ok(reg) => {
                    assert_eq!(reg.arm, arm, "{method}");
                    format!("{method} metal {:#010X}", reg.behaviour)
                }
                Err(e) => format!("{method} slag {}", bucket(e, &methods)),
            }
        } else {
            "no emitter".to_string()
        };
        got.push((p["id"].as_str().unwrap().to_string(), line));
    }
    // Re-pinned on codebook page 1. On the ore-order basis 10 of these were
    // metal; on the basis the kiosk and RBAC share, 9 of their methods touch
    // a page-2 field, which is of another graph (EXO-619).
    let page2_dep = "slag UnknownField DependsPath: a field on another page";
    let page2_read = "slag UnknownField Reads: a field on another page";
    let path_dep = "slag UnknownField DependsPath: a relation path";
    let mut expected: Vec<(String, String)> = vec![
        ("P1", format!("_compute_abnormal_warnings {page2_dep}")),
        ("P2", format!("_compute_abnormal_warnings {page2_dep}")),
        ("P3", format!("_compute_amount {path_dep}")),
        ("P4", format!("_compute_amount {path_dep}")),
        ("P5", format!("_post {page2_read}")),
        ("P6", format!("button_cancel {page2_read}")),
        // The first emitter group with a DO address: an onchange method binds
        // as a field trigger since OGAR #443 (EXO-635).
        (
            "P7",
            "_onchange_invoice_vendor_bill metal 0x0202F881".to_string(),
        ),
        ("P8", format!("action_switch_move_type {page2_read}")),
        (
            "P9",
            format!("_compute_is_draft_duplicated_ref_ids {page2_read}"),
        ),
        (
            "P10",
            format!("_compute_is_draft_duplicated_ref_ids {page2_read}"),
        ),
        ("P11", format!("_compute_needed_terms {page2_read}")),
        ("P12", format!("_compute_needed_terms {page2_read}")),
        ("P13", format!("button_draft {page2_read}")),
        (
            "P14",
            format!("_compute_show_payment_term_details {page2_dep}"),
        ),
        (
            "P15",
            format!("_compute_show_payment_term_details {page2_dep}"),
        ),
    ]
    .into_iter()
    .map(|(id, l)| (id.to_string(), l))
    .collect();
    expected.extend((16..=25).map(|n| (format!("P{n}"), "no emitter".to_string())));
    assert_eq!(got, expected);
}
