//! A note is rendered as Odoo keeps it. `fixtures/notes.ndjson` has Odoo's own
//! answers (`scripts/oracle/notes.py`).

use od_invoice::note;
use serde_json::{json, Value as Json};

const KEPT: &str = include_str!("fixtures/notes.ndjson");

#[test]
fn a_document_is_rendered_as_odoo_keeps_it() {
    let (mut headings, mut spaces, mut references) = (0, 0, 0);
    for line in KEPT.lines() {
        let case: Json = serde_json::from_str(line).unwrap();
        let kept = case["kept"].as_str().unwrap();
        assert!(note::is_document(&case["document"]), "{line}");
        assert_eq!(note::html(&case["document"]).as_deref(), Ok(kept), "{line}");
        headings += usize::from(kept.contains("<h3>"));
        spaces += usize::from(kept.contains("&nbsp;"));
        references += usize::from(kept.contains("&amp;#65;"));
    }
    // The answers are of more than one kind.
    assert_eq!(KEPT.lines().count(), 400);
    assert!(
        headings > 10 && spaces > 10 && references > 10,
        "{headings} {spaces} {references}"
    );
}

fn document(nodes: Json) -> Json {
    json!({ "version": "doc-compose.v1", "nodes": nodes, "root": 0 })
}

#[test]
fn what_html_would_not_keep_is_refused() {
    let text = |text: &str| {
        document(json!([
            { "kind": "document", "children": [1] },
            { "kind": "paragraph", "children": [2] },
            { "kind": "text", "text": text },
        ]))
    };
    assert_eq!(note::html(&text("Net 30")).as_deref(), Ok("<p>Net 30</p>"));
    for (refused, why) in [
        (text("two\nlines"), "U+000A"),
        (text("a bell\u{7}"), "U+0007"),
        (
            document(
                json!([{ "kind": "document", "children": [1] }, { "kind": "text", "text": "bare" }]),
            ),
            "outside of a paragraph",
        ),
        (
            document(json!([
                { "kind": "document", "children": [1] },
                { "kind": "paragraph", "children": [2] },
                { "kind": "object_slot", "slot": {
                    "target": { "app": "odoo", "class": "partner", "id": "7" },
                    "class_view": "partner.inline", "field_mask": 1,
                    "resolution": { "mode": "live" } } },
            ])),
            "an object within a note",
        ),
        // What is no document of this version is not one at all.
        (
            json!({ "version": "doc-compose.v1", "nodes": [], "root": 0 }),
            "out of range",
        ),
    ] {
        let said = note::html(&refused).unwrap_err();
        assert!(said.contains(why), "{said}");
    }
    assert!(!note::is_document(&json!("<p>Net 30</p>")));
    assert!(!note::is_document(&json!({ "version": "doc-compose.v2" })));
}

/// What the template renders is known again, so that a copy of a record keeps
/// its note; any other markup is not.
#[test]
fn what_was_rendered_is_known_again() {
    for line in KEPT.lines() {
        let case: Json = serde_json::from_str(line).unwrap();
        let kept = case["kept"].as_str().unwrap();
        assert!(note::is_rendered(kept), "{kept}");
    }
    for other in [
        "Net 30",
        "<p>Net 30",
        "<p>Net 30</p>tail",
        "<p>a<br>b</p>",
        "<p class=\"x\">a</p>",
        "<div>a</div>",
        "<h1>a</h1>",
        "<h2>a</h3>",
        "<p>a &copy; b</p>",
        "<p>a & b</p>",
        "<p>a > b</p>",
        "<p>a\u{a0}b</p>",
        "<p>two\nlines</p>",
        "<p><b>bold</b></p>",
        "<!-- c --><p>a</p>",
    ] {
        assert!(!note::is_rendered(other), "{other}");
    }
}
