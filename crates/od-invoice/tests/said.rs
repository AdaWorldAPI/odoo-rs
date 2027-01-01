//! What is said of a record is kept as Odoo keeps it. `fixtures/said.ndjson`
//! has Odoo's own answers (`scripts/oracle/said.py`).

use od_invoice::said;

const KEPT: &str = include_str!("fixtures/said.ndjson");

#[test]
fn a_message_is_kept_as_odoo_keeps_it() {
    let (mut bare, mut spans, mut paragraphs, mut frames, mut empty) = (0, 0, 0, 0, 0);
    let mut wrong = Vec::new();
    for line in KEPT.lines() {
        let (given, kept): (String, String) = serde_json::from_str(line).unwrap();
        if said::cleaned(&given).as_deref() != Some(&*kept) {
            wrong.push(format!(
                "{given:?}\n  odoo {kept:?}\n  here {:?}",
                said::cleaned(&given)
            ));
        }
        bare += usize::from(kept.starts_with("<a "));
        spans += usize::from(kept.starts_with("<span>"));
        paragraphs += usize::from(kept.starts_with("<p>"));
        frames += usize::from(kept.starts_with("<div "));
        empty += usize::from(kept.is_empty());
    }
    assert!(
        wrong.is_empty(),
        "{} differ, as\n{}",
        wrong.len(),
        wrong[..wrong.len().min(8)].join("\n")
    );
    // The answers are of every kind.
    assert_eq!(KEPT.lines().count(), 1216);
    let breaks = KEPT.lines().filter(|l| l.contains("<br>")).count();
    let changes = KEPT.lines().filter(|l| l.contains("trackingOld")).count();
    let kinds = [bare, spans, paragraphs, frames, empty, breaks, changes];
    assert!(kinds.iter().all(|kind| *kind >= 5), "{kinds:?}");
}
