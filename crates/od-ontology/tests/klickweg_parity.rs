//! **Klickweg structure parity** — the odoo → odoo-rs navigation-topology
//! closure, consuming ruff's Odoo arms (ruff #66/#67) over COMMITTED verbatim
//! fixtures.
//!
//! # What "finalized" means here
//!
//! 1. **Harvest parity** — the upstream `extract_odoo_nav_edges` arm runs
//!    over this repo's committed real-source fixtures (`data/
//!    account_move_real.py`, verbatim, 7 380 lines; `data/nav/*.xml`,
//!    verbatim from the real `account` addon) and its edge set is PINNED.
//!    Both shapes are exercised: Shape A (code-side `act_window` dict
//!    return) and Shape B (data-side action record + menuitem, joined
//!    CROSS-FILE — the menu file and the action records are separate real
//!    files, the exact condition ruff #66 fixed).
//! 2. **Corpus carriage** — the edges lift to `navigates_to` triples that
//!    round-trip through the closed-vocabulary `from_ndjson` (proving
//!    `Predicate::NavigatesTo` rides the same SPO corpus as the core-7),
//!    and `data/account_nav.spo.ndjson` is the committed artifact, byte-
//!    equal to a fresh harvest (drift fuse: fixture or arm moves → this
//!    fails → re-measure, re-pin, say so in the commit).
//! 3. **Connectivity probe** — menu-rooted reachability over the harvested
//!    graph (the odoo-rs analog of op-nexgen's boot-time klickweg check).
//!    The named contract ask LANDED (lance-graph `contract::class_view::
//!    {screens_reachable_from, nav_is_fully_connected}`, the JUMP half of
//!    the topology Lego kit): under the `fieldmask` feature this probe
//!    DELEGATES to the brick, keeping the local BFS as an independent
//!    oracle and pinning their agreement — two implementations, one
//!    answer, or the test fails loud.
//! 4. **View-skin parity** — the upstream `extract_odoo_view_field_sets`
//!    (fourth skin, hop-exact since ruff #67) agrees with this repo's
//!    hop-aware `extract_view_fields` on the shared surface: top-level
//!    this-model fields of the real `account_move_form_view.xml`. The two
//!    harvests can never silently disagree; `relation_hops` stays the
//!    local refinement (see `view_mask.rs`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

use od_ontology::extract_view_fields;
use ruff_python_spo::{
    extract_odoo_nav_edges_with_report, extract_odoo_view_field_sets, NavVocab, ViewTarget,
};

/// The closed screen vocabulary for the nav harvest: the corpus models plus
/// the menu-wired screens of the vendored real menu file.
const SCREENS: &[&str] = &[
    "account_move",
    "account_move_line",
    "account_move_reversal",
    "account_account",
    "account_analytic_line",
    "account_tax",
    "res_partner",
    "res_company",
    "account_journal",
    "account_payment",
    "account_bank_statement",
    "account_fiscal_position",
    "account_journal_group",
    "account_incoterms",
];

/// The workspace-root `data/` directory, resolved from this crate's manifest
/// dir (tests run with CWD = the package root, not the workspace root).
fn data_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn vocab() -> NavVocab {
    NavVocab {
        screens: SCREENS.iter().map(|s| (*s).to_string()).collect(),
    }
}

/// 1 + 2 — harvest pins + corpus carriage.
#[test]
fn klickweg_harvest_pins_and_corpus_carriage() {
    let (edges, report) = extract_odoo_nav_edges_with_report(&data_root(), &vocab());

    // ── Harvest pins (2026-07-09 fuses; re-pin deliberately on change) ──
    assert_eq!(
        report.py_files, 2,
        "the vendored real account_move.py + account_account.py (2026-12-15, \
         the account form's Taxes stat button returns its act_window)"
    );
    assert_eq!(
        report.xml_files, 7,
        "form-view fixture + 5 vendored account nav files (account_move_views.xml \
         and the reversal wizard's account_move_reversal_view.xml since \
         2026-12-15) + the analytic parent views (data/nav/analytic/, region \
         join)"
    );
    assert_eq!(
        report.raw_act_window_refs, 34,
        "act_window dicts in the .py files + action records in the nav XMLs \
         (account_move.py's 11 + account_account.py's 1 + \
         account_move_views.xml's 21 + the reversal wizard's 1)"
    );
    assert_eq!(
        report.raw_button_action_refs, 3,
        "`type=\"action\"` buttons in the vendored views; Reverse (`%(xml_id)d`) \
         and the account form's Balance button (bare `account.xml_id`, since \
         2026-12-15) join an action vendored here; the third is the form-view \
         fixture's copy of Reverse, whose edge de-duplicates into the first"
    );
    let flat: Vec<String> = edges
        .iter()
        .map(|e| format!("{} -> {} [{}]", e.source, e.target, e.via))
        .collect();
    assert_eq!(
        flat,
        vec![
            "account_account -> account_move_line [button_action]",
            "account_account -> account_tax [act_window_return]",
            "account_move -> account_move [act_window_return]",
            "account_move -> account_move_reversal [button_action]",
            "menu -> account_account [menuitem]",
            "menu -> account_analytic_line [menuitem]",
            "menu -> account_move [menuitem]",
            "menu -> account_move_line [menuitem]",
        ],
        "Shape A (code-side: account_move's and the account form's Taxes \
         act_window returns) + Shape B (cross-file menu joins) + Shape C (the \
         move form's Reverse button, EXO-637, and the account form's Balance \
         button) — the pinned Klickweg of the committed fixture slice"
    );
    // The Reverse button opens the reversal wizard as a modal (`target`
    // `new`); every other pinned edge navigates in place.
    let popups: Vec<String> = edges
        .iter()
        .filter(|e| e.popup)
        .map(|e| format!("{} -> {}", e.source, e.target))
        .collect();
    assert_eq!(popups, ["account_move -> account_move_reversal"]);

    // ── Corpus carriage: triples round-trip the closed vocabulary ──
    let triples: Vec<_> = edges.iter().map(|e| e.to_triple("odoo")).collect();
    let ndjson = ruff_spo_triplet::to_ndjson(&triples);
    let parsed = ruff_spo_triplet::from_ndjson(&ndjson)
        .expect("navigates_to must be in the closed predicate vocabulary");
    assert_eq!(parsed, triples, "lossless ndjson round-trip");

    // ── Committed-artifact fuse ──
    let committed = std::fs::read_to_string(data_root().join("account_nav.spo.ndjson"))
        .expect("data/account_nav.spo.ndjson is committed");
    assert_eq!(
        ndjson, committed,
        "fresh harvest must byte-match the committed nav corpus — fixture or \
         upstream arm moved; re-generate (examples/kw_measure.rs), re-pin, \
         and say so in the commit"
    );
}

/// 3 — menu-rooted reachability (the boot-check analog, as a probe).
#[test]
fn klickweg_menu_rooted_reachability() {
    let (edges, _) = extract_odoo_nav_edges_with_report(&data_root(), &vocab());

    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for e in &edges {
        adj.entry(e.source.as_str())
            .or_default()
            .push(e.target.as_str());
    }
    let mut reachable: BTreeSet<&str> = BTreeSet::new();
    let mut queue: VecDeque<&str> = VecDeque::from(["menu"]);
    while let Some(node) = queue.pop_front() {
        for &next in adj.get(node).into_iter().flatten() {
            if reachable.insert(next) {
                queue.push_back(next);
            }
        }
    }

    // Every menuitem-wired screen of the vendored real menu file is
    // menu-reachable (pinned set for this fixture slice).
    assert_eq!(
        reachable.iter().copied().collect::<Vec<_>>(),
        vec![
            "account_account",
            "account_analytic_line",
            "account_move",
            "account_move_line",
            "account_move_reversal",
            "account_tax"
        ],
        "menu-rooted reachable set (2026-12-15 fuse; the reversal wizard is \
         reached through the form's Reverse button, account_tax through the \
         account form's Taxes button)"
    );

    // The Shape-A component (`account_move`'s code-side act_window return) is
    // no longer disjoint from the menu root: account_move_views.xml, vendored
    // 2026-12-15, carries account_move's own action records, so the menu
    // reaches the screen the kiosk serves. Until then this assertion read the
    // other way and named that file as the missing wiring.
    let sources: BTreeSet<&str> = edges.iter().map(|e| e.source.as_str()).collect();
    assert!(
        sources.contains("account_move") && reachable.contains("account_move"),
        "account_move has its code-side edge and is menu-reachable"
    );
}

/// 4 — the fourth skin agrees with the local hop-aware extractor on the
/// shared surface (top-level this-model fields of the REAL form view).
#[test]
fn upstream_view_skin_matches_local_top_level_fields() {
    // Local (hop-aware) harvest of the committed real form view.
    let xml = include_str!("../../../data/account_move_form_view.xml");
    let local = extract_view_fields(xml);
    let form = local
        .iter()
        .find(|v| v.model == "account.move")
        .expect("the fixture carries the account.move form view");
    let local_top: BTreeSet<String> = form.fields.iter().cloned().collect();
    assert!(
        !form.relation_hops.is_empty(),
        "the real form view nests line grids — hops must be present locally \
         (they are the local refinement the upstream set-level arm omits)"
    );

    // Upstream (set-level, hop-exact since ruff #67) harvest of data/.
    let target = ViewTarget {
        model: "account_move".to_string(),
        receivers: vec![], // record-scoped arm; receivers deliberately unused
        fields: local_top.iter().cloned().collect(),
    };
    let sets = extract_odoo_view_field_sets(&data_root(), &[target]);
    let upstream = sets
        .iter()
        .find(|s| s.view.starts_with("account_move_form_view.xml#"))
        .expect("upstream arm harvests the same committed form view");

    let upstream_ref: BTreeSet<String> = upstream.referenced.iter().cloned().collect();
    assert_eq!(
        upstream_ref, local_top,
        "PARITY: upstream `referenced` (depth-0 arch fields) must equal the \
         local extractor's top-level `fields` on the same real view — the \
         two harvests may never silently disagree on the shared surface"
    );
    // And on this input the closed vocab IS the local set, so fields == referenced.
    assert_eq!(upstream.fields, upstream.referenced);
}

/// 3b — the contract brick (JUMP half of the topology kit) agrees with the
/// local BFS oracle on the same harvested graph, and its exact-equality
/// connectivity semantics behave as documented. Runs under `fieldmask`
/// (lance-graph-contract is an optional dep of this crate).
#[cfg(feature = "fieldmask")]
#[test]
fn contract_nav_brick_agrees_with_the_bfs_oracle() {
    use lance_graph_contract::class_view::{
        nav_is_fully_connected, screens_reachable_from, ComputeEdge, WideFieldMask,
    };

    let (edges, _) = extract_odoo_nav_edges_with_report(&data_root(), &vocab());

    // Universe = the SERVED closed vocabulary + the synthetic menu root —
    // deliberately NOT derived from the harvested edges (codex P2 on #31: an
    // edge-derived universe auto-declares every endpoint a screen, so a
    // dangling click to an out-of-vocab target could never fail the
    // exact-equality connectivity check).
    let mut universe: Vec<&str> = SCREENS.to_vec();
    universe.push("menu");
    universe.sort_unstable();
    universe.dedup();
    // Closed-vocab guard: every harvested endpoint must be a declared screen
    // BEFORE any ComputeEdge is minted. Today the upstream arm vocab-gates
    // targets (and this fixture's sources are in-vocab models), so this holds;
    // a harvester regression emitting a stray endpoint fails HERE, loudly,
    // instead of silently widening the screen universe.
    for e in &edges {
        for endpoint in [e.source.as_str(), e.target.as_str()] {
            assert!(
                universe.contains(&endpoint),
                "edge endpoint `{endpoint}` is outside the closed SCREENS \
                 vocabulary (+ menu root) — dangling click or source drift"
            );
        }
    }
    let pos = |name: &str| -> u8 {
        u8::try_from(
            universe
                .iter()
                .position(|n| *n == name)
                .expect("in universe"),
        )
        .expect("fixture universe is tiny")
    };

    // Map harvested edges onto the brick's `ComputeEdge` representation
    // (target = destination screen, inputs = source screens). The
    // `&'static [u8]` inputs are leaked — bounded, test-only.
    let compute_edges: Vec<ComputeEdge> = edges
        .iter()
        .map(|e| ComputeEdge {
            target: pos(&e.target),
            inputs: Box::leak(vec![pos(&e.source)].into_boxed_slice()),
        })
        .collect();

    // ── Delegated reachability == BFS oracle (plus the root itself, which
    //    the brick always includes) ──
    let reached = screens_reachable_from(pos("menu"), &compute_edges);
    let reached_names: Vec<&str> = universe
        .iter()
        .enumerate()
        .filter(|(i, _)| reached.has(u8::try_from(*i).expect("tiny")))
        .map(|(_, n)| *n)
        .collect();
    assert_eq!(
        reached_names,
        vec![
            "account_account",
            "account_analytic_line",
            "account_move",
            "account_move_line",
            "account_move_reversal",
            "account_tax",
            "menu"
        ],
        "contract brick must agree with the BFS oracle (root included by the brick)"
    );

    // ── Exact-equality connectivity semantics ──
    // Full screen universe: NOT fully connected. The vocabulary declares
    // screens (account_tax, res_partner, …) whose menu wiring lives in addon
    // files not vendored here, so the menu root does not reach them.
    let universe_refs: Vec<&str> = universe.clone();
    let all_screens = WideFieldMask::from_universe_present(&universe_refs, &universe_refs)
        .expect("fixture universe is far under the 256-SoC cap");
    assert!(
        !nav_is_fully_connected(pos("menu"), &compute_edges, &all_screens),
        "screens without vendored menu wiring must fail full connectivity"
    );
    // Restricted to the menu-reachable screens: exactly connected.
    assert!(
        nav_is_fully_connected(pos("menu"), &compute_edges, &reached),
        "reached == screens is the brick's exact-equality invariant"
    );
}
