//! What a change makes due on the same record, by the masks and by Odoo.

use std::collections::BTreeSet;

use lance_graph_contract::class_view::WideFieldMask;
use od_invoice::when::{Unplaced, When};
use od_invoice::{behaviour, registry};

const TRIGGERS: &str = include_str!("../../../harvest/registry/triggers.tsv");

/// By field, the stored fields of the same record that Odoo computes after its
/// change: the root of its tree.
fn root(field: &str) -> BTreeSet<String> {
    let mut lines = TRIGGERS.lines().filter_map(|l| l.split_once('\t'));
    let Some((_, tree)) = lines.find(|(of, _)| *of == field) else {
        return BTreeSet::new();
    };
    let tree: serde_json::Value = serde_json::from_str(tree).expect("a tree");
    let root = tree[0].as_array().expect("its root");
    let names = root.iter().map(|f| f.as_str().expect("a field").to_owned());
    names.collect()
}

/// Two fields that one method computes, called with the names of either: a
/// change makes due the one that is computed after it. What is called is the
/// same method.
#[test]
fn a_method_with_arguments_makes_due_what_they_name() {
    let registry = registry().expect("it reads");
    let when = When::new(&registry).expect("it is registered");
    let model = "account.move";
    let fields: Vec<&str> = when.fields(model).collect();
    let after = |name: &str| {
        let at = fields.iter().position(|f| *f == name).expect("a field");
        let changed = WideFieldMask::from_positions(&[u8::try_from(at).expect("a position")]);
        let due = when.due(model, &changed).expect("it is asked");
        let due = fields.iter().enumerate().filter(|(p, _)| due.has(*p as u8));
        let due: Vec<&str> = due.map(|(_, name)| *name).collect();
        (when.called(model, &changed).expect("it is asked"), due)
    };
    let (pdf, xml) = (after("invoice_pdf_report_file"), after("ubl_cii_xml_file"));
    // The button follows from the PDF.
    assert_eq!(pdf.1, ["invoice_pdf_report_id", "highlight_send_button"]);
    assert_eq!(xml.1, ["ubl_cii_xml_id"]);
    assert_eq!((pdf.0.len(), &pdf.0), (1, &xml.0));
}

#[test]
fn a_change_calls_what_odoo_computes_after_it() {
    let registry = registry().expect("it reads");
    let when = When::new(&registry).expect("it is registered");
    let not_compiled: BTreeSet<String> = when
        .unplaced()
        .iter()
        .flat_map(|unplaced| {
            let Unplaced::NotCompiled(model, method) = unplaced else {
                return Vec::new();
            };
            let fields = registry.fields(model).filter(|(_, f)| f.compute == *method);
            fields.map(|(name, _)| format!("{model}.{name}")).collect()
        })
        .collect();
    let (mut same, mut due, mut for_want_of_a_method) = (0, 0, 0);
    let mut through_lines = BTreeSet::new();
    for model in behaviour::models() {
        let fields: Vec<&str> = when.fields(model).collect();
        for (at, field) in fields.iter().enumerate() {
            let changed = WideFieldMask::from_positions(&[u8::try_from(at).expect("a position")]);
            let found = when.due(model, &changed).expect("it is asked");
            let found = fields
                .iter()
                .enumerate()
                .filter(|(p, _)| found.has(*p as u8));
            let stored = |name: &str| registry.field(model, name).is_some_and(|f| f.stored);
            let found = found.filter(|(_, name)| stored(name));
            let found: BTreeSet<String> =
                found.map(|(_, name)| format!("{model}.{name}")).collect();
            let field = format!("{model}.{field}");
            let wanted = root(&field);
            assert!(
                found.is_subset(&wanted),
                "{field}: {found:?}, Odoo {wanted:?}"
            );
            due += found.len();
            if found == wanted {
                same += 1;
            } else if wanted.difference(&found).all(|f| not_compiled.contains(f)) {
                for_want_of_a_method += 1;
            } else {
                through_lines.insert(field);
            }
        }
    }
    assert_eq!((same, for_want_of_a_method, due), (2986, 38, 737));
    // These change something on the lines, and that something on the move again.
    let by_lines = [
        "company_currency_id",
        "company_id",
        "date",
        "invoice_currency_rate",
        "invoice_date",
        "taxable_supply_date",
    ];
    let by_lines = by_lines.map(|name| format!("account.move.{name}"));
    assert_eq!(through_lines, BTreeSet::from(by_lines));
}

#[test]
fn what_has_no_address_is_named() {
    let when = When::new(&registry().expect("it reads")).expect("it is registered");
    let related = when
        .unplaced()
        .iter()
        .filter(|u| matches!(u, Unplaced::Related(..)));
    let not_compiled = when
        .unplaced()
        .iter()
        .filter(|u| matches!(u, Unplaced::NotCompiled(..)));
    let counts = (
        when.addresses().count(),
        related.count(),
        not_compiled.count(),
    );
    assert_eq!(counts, (575, 597, 258));
}

/// ON is the class that the address names. What sets a method off is not in it.
#[test]
fn on_is_where_and_never_what_sets_it_off() {
    let when = When::new(&registry().expect("it reads")).expect("it is registered");
    for address in when.addresses() {
        let method = behaviour::method(address).expect("a method stands there");
        assert!(behaviour::is_on(address, method.model), "{address:#010X}");
        let binding = when.binding(address).expect("it is registered");
        assert!(binding.on.is_empty(), "{}", method.name);
    }
}
