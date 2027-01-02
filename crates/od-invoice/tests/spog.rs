//! The graph of the registry against the trigger trees that a running Odoo had.

use std::collections::BTreeSet;

use od_invoice::behaviour;
use od_invoice::spog::Spog;
use od_orm::{Registry, Triggers};

type Id = (String, String);

fn triggers() -> Triggers {
    Triggers::parse(include_str!("../../../harvest/registry/triggers.tsv")).unwrap()
}

/// What is due after a change of `of` by Odoo's trees, through any number of fields.
/// `left` gets the models that a way leads over and the harvest has not.
fn by_trees(
    trees: &Triggers,
    registry: &Registry,
    of: &Id,
    left: &mut BTreeSet<String>,
) -> BTreeSet<Id> {
    let (mut due, mut open) = (BTreeSet::new(), vec![of.clone()]);
    while let Some((model, name)) = open.pop() {
        for (next, way) in trees.branches(&model, &[&name]) {
            let unknown = way.iter().find(|by| registry.field(&by.0, &by.1).is_none());
            if let Some((model, _)) = unknown {
                left.insert(model.clone());
            } else if due.insert(next.clone()) {
                open.push(next);
            }
        }
    }
    due
}

#[test]
fn a_change_makes_due_what_it_does_in_odoo() {
    let (trees, registry) = (triggers(), od_invoice::registry().unwrap());
    let mut graph = Spog::new().unwrap();
    let is_stored = |id: &Id| registry.field(&id.0, &id.1).is_some_and(|f| f.stored);
    let (mut asked, mut found, mut left) = (0, 0, BTreeSet::new());
    for of in trees.fields() {
        if graph.without_class.contains(&of.0) {
            continue;
        }
        let after = graph.after(&of.0, &[&of.1]).unwrap();
        let ours: BTreeSet<Id> = after
            .due
            .into_iter()
            .filter(|id| is_stored(id) && id != of)
            .collect();
        let mut odoos = by_trees(&trees, &registry, of, &mut left);
        odoos.retain(|id| is_stored(id) && id != of && !graph.without_class.contains(&id.0));
        assert_eq!(ours, odoos, "after a change of {of:?}");
        asked += 1;
        found += ours.len();
    }
    // Not harvested, so none of its fields is ever computed here.
    assert_eq!(left, BTreeSet::from(["ir.actions.server".to_owned()]));
    let without = [
        "account.code.mapping",
        "account.incoterms",
        "mail.activity.type",
        "mail.mail",
        "mail.message.schedule",
        "payment.method",
        "payment.provider",
        "payment.token",
        "payment.transaction",
        "product.attribute",
        "product.attribute.value",
        "product.combo",
        "product.combo.item",
        "product.tag",
        "product.template.attribute.exclusion",
        "product.uom",
        "properties.base.definition",
        "report.paperformat",
        "res.partner.industry",
    ];
    assert_eq!(graph.without_class, without);
    assert_eq!((trees.fields().count(), asked, found), (299, 281, 2053));
}

/// The way from a change to what is done is by address, on the class it is done on.
#[test]
fn a_change_leads_to_the_addresses_of_what_is_done() {
    let mut graph = Spog::new().unwrap();
    let registry = od_invoice::registry().unwrap();
    let after = graph.after("account.move", &["partner_id"]).unwrap();
    let mut computes = BTreeSet::new();
    for (model, name) in &after.due {
        let method = registry.field(model, name).unwrap().method();
        computes.extend(behaviour::address(model, method));
    }
    assert_eq!(after.computes, computes.into_iter().collect::<Vec<_>>());
    let classes: BTreeSet<u32> = after.computes.iter().map(|at| at >> 16).collect();
    assert!(
        classes.len() > 1 && !classes.contains(&0xFFFF),
        "{classes:?}"
    );
    let checks = |field: &str| {
        let of = registry.checked().filter(|(model, _, fields)| {
            *model == "account.move" && fields.iter().any(|known| known == field)
        });
        of.filter_map(|(model, method, _)| behaviour::address(model, method))
            .collect::<BTreeSet<u32>>()
    };
    let checked = |at: Vec<u32>| at.into_iter().collect::<BTreeSet<u32>>();
    assert_eq!(checked(after.checks), checks("partner_id"));
    let journal = graph.after("account.move", &["journal_id"]).unwrap();
    assert!(!journal.checks.is_empty());
    assert_eq!(checked(journal.checks), checks("journal_id"));
    assert!(graph.after("account.move", &["no such"]).is_err());
}
