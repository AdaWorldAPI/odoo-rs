//! **Structure parity, render half** — furnace playbook §6 render-side parity:
//! render, parse the markup back, re-derive, compare.
//!
//! The oracle: every harvested Odoo screen's regions are rendered into the
//! a2ui-rs frame (`a2ui_layout::frame`) through the OGAR fieldview template
//! (`ogar_render_askama::render_field_view`); the markup is then read back and
//! the `[regions]` section of ruff's nav digest is re-derived from it. The
//! re-derived section must equal the digest exactly, except for named slag
//! that is listed and counted, never dropped silently.
//!
//! Inputs are the committed region corpus `data/nav/account_regions.spo.ndjson`,
//! the dock-token map `odoo_regions.conf`, and the region-to-zone map
//! `a2ui_zones.conf`. The digest comes from ruff's own `build_nav_digest`
//! (reused, never reimplemented). Everything the render cannot carry is typed
//! slag (`SlagReason`) with a one-sentence remedy.

use std::collections::{BTreeMap, BTreeSet};

use a2ui_layout::{frame, LayoutMode, Region};
use ogar_render_askama::field_view::{render_field_view, FieldView};
use ruff_spo_triplet::{build_nav_digest, from_ndjson, parse, Triple};

const REGIONS_NDJSON: &str = include_str!("../../../data/nav/account_regions.spo.ndjson");
const REGIONS_CONF: &str = include_str!("../../../data/nav/odoo_regions.conf");
const ZONES_CONF: &str = include_str!("../../../data/nav/a2ui_zones.conf");

/// One control of a `[regions]` line.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    control: String,
    order: Option<u32>,
    popup_opener: bool,
}

/// One parsed `<screen> / <region>: <entries>` line of the digest.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RegionLine {
    screen: String,
    region: String,
    entries: Vec<Entry>,
}

/// Why a digest entry (or line) does not survive the render.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum SlagReason {
    NoZone,
    PopupOpener,
    Unaddressed,
    SubjectSplit,
}

impl SlagReason {
    fn remedy(self) -> &'static str {
        match self {
            SlagReason::NoZone => {
                "a2ui-layout has no zone for this region (a popup is an overlay); needs an overlay surface, not a frame zone"
            }
            SlagReason::PopupOpener => {
                "opening a popup is behaviour; it must render as an ActionRef by ActionDef ordinal (T2), which needs the action join"
            }
            SlagReason::Unaddressed => {
                "the harvest carries no tab_order, so the control has no layout address to render at"
            }
            SlagReason::SubjectSplit => {
                "the screen id contains a '.' after the view id: a dotted control name (an xmlid such as account.action_move_line_select) was split at its last '.'; the producer must write the subject through ruff's RegionSubject codec, which encodes the dot"
            }
        }
    }
}

/// One named piece of residue. For `SubjectSplit` the control is empty.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Slag {
    reason: SlagReason,
    screen: String,
    region: String,
    control: String,
}

fn slag(reason: SlagReason, screen: &str, region: &str, control: &str) -> Slag {
    Slag {
        reason,
        screen: screen.to_string(),
        region: region.to_string(),
        control: control.to_string(),
    }
}

/// The lines strictly between `[regions]` and the next `[section]` header.
fn digest_regions(digest: &str) -> Vec<String> {
    digest
        .lines()
        .skip_while(|l| *l != "[regions]")
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .map(str::to_string)
        .collect()
}

fn parse_entry(raw: &str) -> Entry {
    assert!(raw.ends_with(')'), "malformed region entry {raw:?}");
    let open = raw
        .rfind('(')
        .unwrap_or_else(|| panic!("malformed region entry {raw:?}: no '('"));
    let order_text = &raw[open + 1..raw.len() - 1];
    let order = if order_text == "-" {
        None
    } else {
        Some(
            order_text
                .parse::<u32>()
                .unwrap_or_else(|_| panic!("malformed order in region entry {raw:?}")),
        )
    };
    let name = &raw[..open];
    let (control, popup_opener) = match name.strip_suffix("→popup") {
        Some(stripped) => (stripped, true),
        None => (name, false),
    };
    assert!(!control.is_empty(), "empty control name in {raw:?}");
    Entry {
        control: control.to_string(),
        order,
        popup_opener,
    }
}

fn parse_region_line(line: &str) -> RegionLine {
    let (screen, rest) = line
        .split_once(" / ")
        .unwrap_or_else(|| panic!("malformed region line (no ' / '): {line:?}"));
    let (region, entries) = rest
        .split_once(": ")
        .unwrap_or_else(|| panic!("malformed region line (no ': '): {line:?}"));
    RegionLine {
        screen: screen.to_string(),
        region: region.to_string(),
        entries: entries.split(", ").map(parse_entry).collect(),
    }
}

/// Reads `zone=<odoo region>:<a2ui marker>` rows. A marker that a2ui-layout
/// does not own is refused (T1: no second vocabulary).
fn parse_zones(conf: &str) -> Vec<(String, Region)> {
    let mut zones: Vec<(String, Region)> = Vec::new();
    for raw in conf.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let body = line
            .strip_prefix("zone=")
            .unwrap_or_else(|| panic!("zone row must start with `zone=`: {line:?}"));
        assert_eq!(
            body.matches(':').count(),
            1,
            "zone row must contain exactly one ':': {line:?}"
        );
        let (odoo_region, marker) = body.split_once(':').expect("one ':' was just asserted");
        let region = Region::all()
            .into_iter()
            .find(|r| r.marker() == marker)
            .unwrap_or_else(|| panic!("marker {marker:?} is not an a2ui-layout marker: {line:?}"));
        assert!(
            zones.iter().all(|(_, r)| r.marker() != marker),
            "two zone rows share the marker {marker:?}"
        );
        assert!(
            zones.iter().all(|(o, _)| o != odoo_region),
            "two zone rows share the odoo region {odoo_region:?}"
        );
        zones.push((odoo_region.to_string(), region));
    }
    zones
}

/// True when the part of the screen id after the first `#` still has a `.`.
fn is_subject_split(screen: &str) -> bool {
    screen
        .split_once('#')
        .is_some_and(|(_, view)| view.contains('.'))
}

/// What survives the render, and what is named residue.
struct Plan {
    lines: Vec<RegionLine>,
    slag: Vec<Slag>,
}

fn plan(digest_lines: &[String], zones: &[(String, Region)]) -> Plan {
    let mut lines = Vec::new();
    let mut residue = Vec::new();
    for raw in digest_lines {
        let line = parse_region_line(raw);
        if !zones.iter().any(|(o, _)| *o == line.region) {
            for e in &line.entries {
                residue.push(slag(
                    SlagReason::NoZone,
                    &line.screen,
                    &line.region,
                    &e.control,
                ));
            }
            continue;
        }
        let mut kept = Vec::new();
        for mut e in line.entries.iter().cloned() {
            if e.order.is_none() {
                residue.push(slag(
                    SlagReason::Unaddressed,
                    &line.screen,
                    &line.region,
                    &e.control,
                ));
                continue;
            }
            if e.popup_opener {
                residue.push(slag(
                    SlagReason::PopupOpener,
                    &line.screen,
                    &line.region,
                    &e.control,
                ));
                // The control still renders as a field; only the suffix is lost.
                e.popup_opener = false;
            }
            kept.push(e);
        }
        if is_subject_split(&line.screen) {
            residue.push(slag(
                SlagReason::SubjectSplit,
                &line.screen,
                &line.region,
                "",
            ));
        }
        if !kept.is_empty() {
            lines.push(RegionLine {
                entries: kept,
                ..line
            });
        }
    }
    residue.sort();
    Plan {
        lines,
        slag: residue,
    }
}

/// Renders every screen into one a2ui frame, regions in their zones.
fn render(lines: &[RegionLine], zones: &[(String, Region)]) -> String {
    let mut by_screen: Vec<(&str, Vec<&RegionLine>)> = Vec::new();
    for line in lines {
        match by_screen.iter_mut().find(|(s, _)| *s == line.screen) {
            Some((_, group)) => group.push(line),
            None => by_screen.push((&line.screen, vec![line])),
        }
    }
    let mut out = String::new();
    for (screen, group) in by_screen {
        let rendered: Vec<(Region, String)> = group
            .iter()
            .map(|line| {
                let zone = zones
                    .iter()
                    .find(|(o, _)| *o == line.region)
                    .map(|(_, r)| *r)
                    .expect("plan keeps only lines that have a zone");
                let fields: Vec<FieldView> = line
                    .entries
                    .iter()
                    .map(|e| FieldView {
                        position: u8::try_from(e.order.expect("plan keeps only addressed entries"))
                            .expect("tab_order fits the u8 layout address"),
                        label: e.control.clone(),
                        predicate: String::new(),
                        value: String::new(),
                    })
                    .collect();
                let html = render_field_view(0, "", "", screen, &fields, &[])
                    .expect("fieldview template renders");
                (zone, html)
            })
            .collect();
        let borrowed: Vec<(Region, &str)> =
            rendered.iter().map(|(r, h)| (*r, h.as_str())).collect();
        out.push_str(&frame(LayoutMode::Standard, &borrowed));
    }
    out
}

/// Undoes askama's HTML escaping (the `&amp;` last, so it never double-decodes).
fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
        .replace("&#39;", "'")
        .replace("&#x2f;", "/")
        .replace("&#47;", "/")
        .replace("&amp;", "&")
}

/// The text between `start` and `end` inside `hay`.
fn between<'a>(hay: &'a str, start: &str, end: &str) -> &'a str {
    let from = hay
        .find(start)
        .unwrap_or_else(|| panic!("markup lacks {start:?}"))
        + start.len();
    let len = hay[from..]
        .find(end)
        .unwrap_or_else(|| panic!("markup lacks {end:?} after {start:?}"));
    &hay[from..from + len]
}

/// Reads the region digest lines back out of the rendered markup.
fn read_back(html: &str, zones: &[(String, Region)]) -> Vec<String> {
    let mut found: BTreeMap<(String, String), Vec<(String, u32)>> = BTreeMap::new();
    for zone_chunk in html.split("data-region=\"").skip(1) {
        let marker = zone_chunk
            .split('"')
            .next()
            .expect("split yields at least one piece");
        let odoo_region = zones
            .iter()
            .find(|(_, r)| r.marker() == marker)
            .map_or_else(
                || panic!("markup carries unknown zone marker {marker:?}"),
                |(o, _)| o.clone(),
            );
        for view in zone_chunk.split("class=\"ogar-fieldview\"").skip(1) {
            let screen = unescape(between(view, "<h2 class=\"fieldview-title\">", "</h2>"));
            let entries = found.entry((screen, odoo_region.clone())).or_default();
            for field in view.split("data-field-pos=\"").skip(1) {
                let pos: u32 = field
                    .split('"')
                    .next()
                    .expect("split yields at least one piece")
                    .parse()
                    .expect("data-field-pos is a number");
                let label = unescape(between(field, "<dt class=\"fieldview-label\">", "</dt>"));
                entries.push((label, pos));
            }
        }
    }
    found
        .iter()
        .map(|((screen, region), entries)| {
            let rendered: Vec<String> = entries.iter().map(|(c, o)| format!("{c}({o})")).collect();
            format!("{screen} / {region}: {}", rendered.join(", "))
        })
        .collect()
}

/// The lines the render is expected to give back: the plan, in digest format.
fn expected(plan: &Plan) -> Vec<String> {
    let mut sorted: Vec<&RegionLine> = plan.lines.iter().collect();
    sorted.sort_by(|a, b| (&a.screen, &a.region).cmp(&(&b.screen, &b.region)));
    sorted
        .iter()
        .map(|line| {
            let entries: Vec<String> = line
                .entries
                .iter()
                .map(|e| {
                    let order = e.order.map_or_else(|| "-".to_string(), |o| o.to_string());
                    format!("{}({order})", e.control)
                })
                .collect();
            format!("{} / {}: {}", line.screen, line.region, entries.join(", "))
        })
        .collect()
}

fn zones() -> Vec<(String, Region)> {
    parse_zones(ZONES_CONF)
}

fn real_digest() -> String {
    let triples = from_ndjson(REGIONS_NDJSON).expect("committed region corpus parses");
    build_nav_digest(&triples, &parse(REGIONS_CONF))
}

fn synthetic(rows: &[(&str, &str, &str)]) -> Vec<Triple> {
    rows.iter()
        .map(|(s, p, o)| Triple {
            s: (*s).to_string(),
            p: (*p).to_string(),
            o: (*o).to_string(),
            f: 1.0,
            c: 0.9,
        })
        .collect()
}

fn plan_of(rows: &[(&str, &str, &str)]) -> Plan {
    let digest = build_nav_digest(&synthetic(rows), &parse(REGIONS_CONF));
    plan(&digest_regions(&digest), &zones())
}

fn field_count(lines: &[String]) -> usize {
    lines
        .iter()
        .map(|l| parse_region_line(l).entries.len())
        .sum()
}

/// Fails if the rendered frames, read back, differ from the digest by anything
/// other than the named slag, or if the comparison is hollow. The real corpus
/// has 43 digest lines and 409 renderable controls; two lines are popup
/// overlays. 25 lines and 316 controls are `account.move` and
/// `account.move.line` screens from `account_move_views.xml`, and 2 lines and
/// 11 controls are the reversal wizard's form from
/// `account_move_reversal_view.xml` (both vendored 2026-12-15 at Odoo
/// 9cd6f090).
#[test]
fn rendered_frames_re_derive_the_region_digest() {
    let digest = real_digest();
    let digest_lines = digest_regions(&digest);
    assert_eq!(
        digest_lines.len(),
        43,
        "the real digest carries 43 region lines"
    );
    let plan = plan(&digest_lines, &zones());
    let html = render(&plan.lines, &zones());
    let back = read_back(&html, &zones());
    assert_eq!(back, expected(&plan));
    assert_eq!(back.len(), 41, "43 digest lines minus the two popup lines");
    assert_eq!(
        field_count(&back),
        409,
        "every renderable control came back"
    );
}

/// Fails if the residue is not exactly the four named items (a new slag
/// entry, or a silently vanished one, changes this list).
#[test]
fn the_real_slag_is_exactly_the_named_residue() {
    let digest_lines = digest_regions(&real_digest());
    let got = plan(&digest_lines, &zones()).slag;
    let want = vec![
        // The "Reverse" button of the account.move form opens the reversal
        // wizard. The producer writes the action reference as Odoo spells it,
        // `%(xmlid)d`, unresolved; the popup line carries that raw spelling as
        // its screen.
        slag(
            SlagReason::NoZone,
            "%(action_view_account_move_reversal)d",
            "popup",
            "%(action_view_account_move_reversal)d",
        ),
        slag(
            SlagReason::NoZone,
            "account",
            "popup",
            "action_move_line_select",
        ),
        // The stat button is named by its action's xml id, and stays on its
        // own screen with the dot in its name (ruff#170).
        slag(
            SlagReason::PopupOpener,
            "account_account_views.xml#view_account_form",
            "center",
            "account.action_move_line_select",
        ),
        slag(
            SlagReason::PopupOpener,
            "account_move_views.xml#view_move_form",
            "top_bar",
            "%(action_view_account_move_reversal)d",
        ),
    ];
    assert_eq!(got, want);
    for s in &got {
        assert!(
            !s.reason.remedy().is_empty(),
            "every slag has a remedy: {s:?}"
        );
    }
}

/// Fails if any of the four slag reasons is unreachable through the real
/// digest path (a reason that cannot fire is decoration).
#[test]
fn every_slag_reason_can_fire() {
    let rows = [
        // A popup opener with a tab_order; its target lands in region `popup`.
        ("odoo:viewa#form.opener", "docked_at", "sheet"),
        ("odoo:viewa#form.opener", "tab_order", "0"),
        ("odoo:viewa#form.opener", "opens_popup", "odoo:menu.item"),
        // A control with no tab_order.
        ("odoo:viewa#form.plain", "docked_at", "sheet"),
        // A dotted control name: the screen id keeps a '.' after the view id.
        ("odoo:viewa#form.account.act", "docked_at", "sheet"),
        ("odoo:viewa#form.account.act", "tab_order", "1"),
        // A control docked at a token that maps to the zoneless popup region.
        ("odoo:viewa#form.cog", "docked_at", "action_menu"),
        ("odoo:viewa#form.cog", "tab_order", "2"),
    ];
    let reasons: BTreeSet<SlagReason> = plan_of(&rows).slag.iter().map(|s| s.reason).collect();
    let all: BTreeSet<SlagReason> = [
        SlagReason::NoZone,
        SlagReason::PopupOpener,
        SlagReason::Unaddressed,
        SlagReason::SubjectSplit,
    ]
    .into_iter()
    .collect();
    assert_eq!(reasons, all);
}

/// Fails if a screen whose controls are all addressed and zoned produces any
/// slag, or if the read-back differs from the plan.
#[test]
fn a_clean_screen_produces_no_slag() {
    let rows = [
        ("odoo:viewa#form.a", "docked_at", "sheet"),
        ("odoo:viewa#form.a", "tab_order", "0"),
        ("odoo:viewa#form.b", "docked_at", "field"),
        ("odoo:viewa#form.b", "tab_order", "1"),
        ("odoo:viewa#form.c", "docked_at", "group"),
        ("odoo:viewa#form.c", "tab_order", "2"),
        ("odoo:viewa#form.d", "docked_at", "header"),
        ("odoo:viewa#form.d", "tab_order", "0"),
        ("odoo:viewb#list.e", "docked_at", "list"),
        ("odoo:viewb#list.e", "tab_order", "0"),
        ("odoo:viewb#list.f", "docked_at", "search"),
        ("odoo:viewb#list.f", "tab_order", "0"),
        ("odoo:viewb#list.g", "docked_at", "search"),
        ("odoo:viewb#list.g", "tab_order", "1"),
    ];
    let plan = plan_of(&rows);
    assert!(plan.slag.is_empty(), "unexpected slag: {:?}", plan.slag);
    assert_eq!(
        plan.lines.len(),
        4,
        "viewa center+top_bar, viewb center+top_bar"
    );
    let back = read_back(&render(&plan.lines, &zones()), &zones());
    assert_eq!(back, expected(&plan));
    assert_eq!(field_count(&back), 7);
}

/// Fails if a region from `odoo_regions.conf` other than `popup` lacks a zone
/// row, or if `popup` gains one.
#[test]
fn the_zone_map_is_total_over_the_frame_regions() {
    let cfg = parse(REGIONS_CONF);
    let regions: BTreeSet<&str> = cfg.regions.iter().map(|(_, r)| r.as_str()).collect();
    assert!(
        regions.contains("popup"),
        "the config names the popup region"
    );
    assert!(
        regions.len() >= 6,
        "the config names all six regions: {regions:?}"
    );
    let zones = zones();
    for region in regions.iter().filter(|r| **r != "popup") {
        assert!(
            zones.iter().any(|(o, _)| o == region),
            "region {region:?} has no zone row in a2ui_zones.conf"
        );
    }
    assert!(
        zones.iter().all(|(o, _)| o != "popup"),
        "popup is an overlay and must not have a frame zone"
    );
}

/// Fails if a zone row without a marker is accepted.
#[test]
#[should_panic(expected = "exactly one ':'")]
fn a_malformed_zone_row_is_refused() {
    let _ = parse_zones("zone=center");
}

/// Fails if a marker outside a2ui-layout's vocabulary is accepted.
#[test]
#[should_panic(expected = "not an a2ui-layout marker")]
fn a_foreign_zone_marker_is_refused() {
    let _ = parse_zones("zone=center:region-sidebar");
}
