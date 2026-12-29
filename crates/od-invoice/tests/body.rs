//! The text of a mail is kept as Odoo keeps it. `fixtures/bodies.ndjson` has
//! Odoo's own answers (`scripts/oracle/bodies.py`).

use od_invoice::body;

const KEPT: &str = include_str!("fixtures/bodies.ndjson");

/// Every text that a template of Odoo makes is taken. Of those put together by
/// chance some are not, and none is taken for something else.
#[test]
fn the_text_of_a_mail_is_kept_as_odoo_keeps_it() {
    let (mut of_templates, mut signed, mut by_chance, mut refused) = (0, 0, 0, 0);
    let mut wrong = Vec::new();
    let mut links = [0; 2];
    for line in KEPT.lines() {
        let (given, kept): (String, String) = serde_json::from_str(line).unwrap();
        // Only the templates write a paragraph so.
        let of_a_template = given.contains("font-size: 13px;");
        // An ordinary link is taken, one that Odoo empties is not.
        let of_a_link = given.contains("x.example/?") || given.contains("x.example:");
        let stays = kept.contains("x.example/?") || kept.contains("x.example:");
        links[usize::from(stays)] += usize::from(of_a_link);
        match body::cleaned(&given) {
            Some(here) if here == kept => {
                of_templates += usize::from(of_a_template);
                by_chance += usize::from(!of_a_template);
                signed += usize::from(kept.contains("quote-container"));
            }
            None if !of_a_template && !(of_a_link && stays) => refused += 1,
            here => wrong.push(format!("{given:?}\n  odoo {kept:?}\n  here {here:?}")),
        }
    }
    let some = wrong[..wrong.len().min(8)].join("\n");
    assert!(wrong.is_empty(), "{} differ, as\n{some}", wrong.len());
    assert!(links[0] > 15 && links[1] > 10, "{links:?}");
    assert!(
        of_templates > 20 && signed > 300 && by_chance > 800 && refused > 300,
        "{of_templates} {signed} {by_chance} {refused}"
    );
}
