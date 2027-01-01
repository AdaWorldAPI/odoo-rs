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
        let (given, kept, _): (String, String, String) = serde_json::from_str(line).unwrap();
        // Only the templates write a paragraph so.
        let of_a_template = given.contains("font-size: 13px;");
        // An ordinary link is taken, one that Odoo empties is not.
        let of_a_link = given.contains("x.example/?") || given.contains("x.example:");
        let stays = kept.contains("x.example/?") || kept.contains("x.example:");
        links[usize::from(stays)] += usize::from(of_a_link);
        match body::cleaned(&given) {
            // What is kept is kept again, as when the form comes back.
            Some(here) if here == kept && body::cleaned(&kept).as_ref() == Some(&kept) => {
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

/// The message is given the text as it was made, or as the form left it, and keeps the
/// same of both.
#[test]
fn the_message_of_a_mail_keeps_its_text_as_odoo_does() {
    let (mut taken, mut signed, mut refused) = (0, 0, 0);
    let mut wrong = Vec::new();
    for line in KEPT.lines() {
        let (given, kept, sent): (String, String, String) = serde_json::from_str(line).unwrap();
        let of_a_template = given.contains("font-size: 13px;");
        for text in [&given, &kept] {
            match body::of_message(text) {
                Some(here) if here == sent => {
                    taken += 1;
                    signed += usize::from(kept.contains("quote-container"));
                }
                None if !of_a_template => refused += 1,
                here => wrong.push(format!("{text:?}\n  odoo {sent:?}\n  here {here:?}")),
            }
        }
    }
    let some = wrong[..wrong.len().min(8)].join("\n");
    assert!(wrong.is_empty(), "{} differ, as\n{some}", wrong.len());
    assert!(
        taken > 2000 && signed > 600 && refused > 600,
        "{taken} {signed} {refused}"
    );
}

/// What tells somebody that a move is theirs, in every language and with names of any
/// kind. What looks like a quote is not taken.
#[test]
fn an_assignment_is_kept_as_odoo_keeps_it() {
    let (mut taken, mut refused) = (0, 0);
    for line in include_str!("fixtures/assigned.ndjson").lines() {
        let (given, kept): (String, String) = serde_json::from_str(line).unwrap();
        match body::of_assignment(&given) {
            here if kept.contains("quote") => {
                assert_eq!(here, None, "{given:?}");
                refused += 1;
            }
            here => {
                assert_eq!(here.as_deref(), Some(&*kept), "{given:?}");
                taken += 1;
            }
        }
    }
    assert!(taken > 300 && refused > 40, "{taken} {refused}");
}
