//! G5a: the per-method behavioural census of account.move, pinned. Each
//! relation stays separate; declared and observed sides are compared, never
//! merged.

use od_ontology::method_census::{census, reads_through_calls, MethodFacts};
use od_ontology::MethodKind;

fn count(
    c: &std::collections::BTreeMap<String, MethodFacts>,
    f: &dyn Fn(&MethodFacts) -> bool,
) -> usize {
    c.values().filter(|m| f(m)).count()
}

#[test]
fn the_method_census_is_pinned() {
    let c = census();
    assert_eq!(c.len(), 360, "declared methods");
    // How many methods carry each relation.
    assert_eq!(
        (
            count(&c, &|m| !m.reads.is_empty()),
            count(&c, &|m| !m.calls.is_empty()),
            count(&c, &|m| !m.calls_unresolved.is_empty()),
            count(&c, &|m| !m.writes.is_empty()),
            count(&c, &|m| !m.writes_if_blank.is_empty()),
            count(&c, &|m| !m.traverses.is_empty()),
            count(&c, &|m| !m.computes.is_empty()),
            count(&c, &|m| !m.raises.is_empty()),
        ),
        (288, 146, 42, 99, 5, 10, 81, 29)
    );
    // Resolved call edges and compute assignments, against their triples.
    assert_eq!(c.values().map(|m| m.calls.len()).sum::<usize>(), 241);
    assert_eq!(
        c.values().map(|m| m.computes.len()).sum::<usize>(),
        94,
        "= emitted_by"
    );
    // Methods the ore says nothing about beyond their declaration.
    assert_eq!(
        count(&c, &|m| m.reads.is_empty()
            && m.calls.is_empty()
            && m.calls_unresolved.is_empty()
            && m.writes.is_empty()
            && m.writes_if_blank.is_empty()
            && m.traverses.is_empty()
            && m.computes.is_empty()
            && m.raises.is_empty()),
        35
    );
}

#[test]
fn name_convention_and_evidence_are_compared_not_merged() {
    let c = census();
    assert_eq!(count(&c, &|m| m.convention == MethodKind::Compute), 84);
    let disagree: Vec<&str> = c
        .values()
        .filter(|m| !m.convention_agrees())
        .map(|m| m.name.as_str())
        .collect();
    assert_eq!(
        disagree,
        [
            "_compute_access_url",
            "_compute_display_name",
            "_compute_linked_attachment_id",
            "_compute_made_sequence_gap",
            "compute_move_sent_values",
        ]
    );
    // A compute by evidence that the name convention misses.
    assert_eq!(c["compute_move_sent_values"].convention, MethodKind::Other);
    assert!(c["compute_move_sent_values"]
        .computes
        .contains("move_sent_values"));
}

#[test]
fn declared_dependencies_and_observed_reads_disagree_as_evidence() {
    let c = census();
    let comp: Vec<&MethodFacts> = c.values().filter(|m| !m.computes.is_empty()).collect();
    let direct = comp
        .iter()
        .filter(|m| !m.depends_not_read().is_empty())
        .count();
    let through = comp
        .iter()
        .filter(|m| {
            let t = reads_through_calls(&c, &m.name);
            m.depends.iter().any(|d| !t.contains(d))
        })
        .count();
    assert_eq!((direct, through), (23, 16));
    assert_eq!(
        comp.iter()
            .filter(|m| !m.read_not_depended().is_empty())
            .count(),
        50
    );
    assert_eq!(
        comp.iter()
            .filter(|m| !m.computed_not_written().is_empty())
            .count(),
        5
    );

    // _compute_date: @api.depends('invoice_date', …). The body reads it only
    // inside the helper it calls (_get_accounting_date_source), so it is
    // unread directly and read through calls.
    let date = &c["_compute_date"];
    assert!(date.depends.contains("invoice_date"));
    assert!(!date.reads.contains("invoice_date"));
    assert!(date.calls.contains("_get_accounting_date_source"));
    assert!(reads_through_calls(&c, "_compute_date").contains("invoice_date"));

    // _compute_payment_state writes payment_state through recordsets derived
    // from self (grouped(...), a loop over a filtered set). The producer binds
    // record variables over self only, so the write is not captured: a
    // producer coverage gap, kept as computed-not-written.
    let ps = &c["_compute_payment_state"];
    assert!(ps.computes.contains("payment_state"));
    assert!(ps.writes.is_empty());
    assert!(ps
        .computed_not_written()
        .contains(&"payment_state".to_owned()));
}

#[test]
fn a_dotted_dependency_is_a_path_not_a_local_member() {
    let c = census();
    let amount = &c["_compute_amount"];
    assert!(amount.depends.iter().all(|d| !d.contains('.')));
    assert_eq!(amount.depends_paths.len(), 13);
    assert!(amount.depends_paths.iter().all(|d| d.contains('.')));
}
