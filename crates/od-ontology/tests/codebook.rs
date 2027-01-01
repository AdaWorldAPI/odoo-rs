//! The append-only codebook: frozen by the one-shot transcode, then only grown.
//!
//! `OD_CODEBOOK_WRITE=1 cargo test -p od-ontology --test codebook` regenerates
//! `data/codebook.tsv` and `src/codebook_gen.rs`; without it the test fails if
//! either is stale.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use od_ontology::codebook::{classify, Codebook, GROUP_CAP};
use od_ontology::codebook_gen;
use od_ontology::field_census::{census, registered, MODEL};
use sha2::{Digest, Sha256};

const HARVEST: &str = include_str!("../../../data/slice_2.spo.ndjson");
const TSV: &str = include_str!("../../../data/codebook.tsv");
const GEN: &str = include_str!("../src/codebook_gen.rs");
const MENUS: &str = include_str!("../../../harvest/views/menus.tsv");
const PAYMENT_FORM: &str = include_str!("../../../harvest/views/account_payment_form.json");
const PARTNER_FORM: &str = include_str!("../../../harvest/views/res_partner_form.json");
const PRODUCT_FORM: &str = include_str!("../../../harvest/views/product_template_form.json");

fn pin() -> String {
    let d = Sha256::digest(HARVEST.as_bytes());
    let hex = d.iter().take(8).fold(String::new(), |mut h, b| {
        let _ = write!(h, "{b:02x}");
        h
    });
    format!("data/slice_2.spo.ndjson sha256:{hex}")
}

fn regenerated() -> Codebook {
    let mut cb = Codebook::from_tsv(TSV).expect("committed codebook parses");
    cb.extend(&classify(HARVEST).expect("harvest classifies").groups);
    // G1b: every field the census admits gets a position. The harvest above
    // never saw these (declared in the pinned file, or added by the ORM), so
    // they are appended after it; a name already positioned is left alone.
    let admitted: BTreeMap<String, String> = census()
        .fields
        .values()
        .filter(|f| f.admitted() && f.position.is_none())
        .map(|f| {
            (
                format!("{MODEL}.{}", f.name),
                "account_move.field".to_owned(),
            )
        })
        .collect();
    cb.extend(&admitted);
    // And every field that a page shows of a payment, a contact or a product: the columns of their
    // lists, and what stands in their forms.
    for (model, form) in [
        ("account.payment", PAYMENT_FORM),
        ("res.partner", PARTNER_FORM),
        ("product.template", PRODUCT_FORM),
    ] {
        let of = model.replace('.', "_");
        let there = registered(model);
        let shown = shown(model, form);
        let positions = shown.into_iter().filter(|name| there.contains_key(name));
        let positions = positions.map(|name| (format!("odoo:{of}.{name}"), format!("{of}.field")));
        cb.extend(&positions.collect());
    }
    cb
}

fn shown(model: &str, form: &str) -> BTreeSet<String> {
    let form: serde_json::Value = serde_json::from_str(form).expect("a form");
    let array = |of: &serde_json::Value| of.as_array().cloned().unwrap_or_default();
    let name = |of: &serde_json::Value| of[0].as_str().expect("a name").to_owned();
    let mut all: BTreeSet<String> = array(&form["head"]).iter().map(name).collect();
    for tab in array(&form["more"]) {
        all.extend(array(&tab[2]).iter().map(name));
    }
    let lists = form["lists"].as_object().expect("lists");
    all.extend(lists.keys().cloned());
    let menus = MENUS.lines().filter(|line| !line.starts_with('#')).nth(1);
    let (_, menus) = menus.and_then(|line| line.split_once('\t')).expect("menus");
    let menus: serde_json::Value = serde_json::from_str(menus).expect("menus");
    for menu in array(&menus).iter().filter(|menu| menu[9] == model) {
        all.extend(array(&menu[5]).iter().map(name));
    }
    all
}

#[test]
fn the_committed_codebook_and_tables_are_current() {
    let cb = regenerated();
    let tsv = cb.to_tsv(&pin());
    let gen = cb.to_rust(&pin());
    if std::env::var_os("OD_CODEBOOK_WRITE").is_some() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        std::fs::write(format!("{root}/data/codebook.tsv"), &tsv).unwrap();
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/src/codebook_gen.rs"),
            &gen,
        )
        .unwrap();
        return;
    }
    assert_eq!(
        TSV, tsv,
        "data/codebook.tsv is stale: regenerate (see module doc)"
    );
    assert_eq!(
        GEN, gen,
        "src/codebook_gen.rs is stale: regenerate (see module doc)"
    );
}

#[test]
fn every_harvested_name_round_trips_through_its_code() {
    let cb = Codebook::from_tsv(TSV).unwrap();
    let tables: BTreeMap<&str, &[&str]> = codebook_gen::GROUPS.iter().copied().collect();
    let mut checked = 0;
    for line in HARVEST.lines().filter(|l| !l.trim().is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        for k in ["s", "p"] {
            let name = v[k].as_str().unwrap();
            let (g, c) = cb
                .code_of(name)
                .unwrap_or_else(|| panic!("{name} has no code"));
            assert_eq!(tables[g][usize::from(c)], name);
            checked += 1;
        }
    }
    assert_eq!(
        checked,
        2 * HARVEST.lines().filter(|l| !l.trim().is_empty()).count()
    );
}

#[test]
fn no_group_exceeds_one_byte_and_the_split_measured_here_holds() {
    let mut sizes: BTreeMap<&str, usize> = BTreeMap::new();
    for (g, names) in codebook_gen::GROUPS {
        assert!(names.len() <= GROUP_CAP, "{g} has {}", names.len());
        sizes.insert(g, names.len());
    }
    // account_move's functions fit one group; its fields fill one and continue.
    assert_eq!(sizes["account_move.fn"], 220);
    assert_eq!(sizes["account_move.field"], GROUP_CAP);
    assert!(sizes["account_move.field#2"] > 0);
    assert!(!sizes.contains_key("account_move.fn#2"));
}

#[test]
fn extending_appends_and_never_moves_an_existing_code() {
    let before = Codebook::from_tsv(TSV).unwrap();
    let mut grown = before.clone();
    let mut new = BTreeMap::new();
    new.insert(
        "odoo:account_move.zz_new_field".to_owned(),
        "account_move.field".to_owned(),
    );
    new.insert("odoo:brand_new_model".to_owned(), "class".to_owned());
    grown.extend(&new);

    assert_eq!(&grown.entries[..before.entries.len()], &before.entries[..]);
    assert_eq!(grown.entries.len(), before.entries.len() + 2);
    // account_move.field is full, so a new field lands at the end of #2.
    let cont = before
        .entries
        .iter()
        .filter(|e| e.group == "account_move.field#2")
        .count();
    assert_eq!(
        grown.code_of("odoo:account_move.zz_new_field"),
        Some(("account_move.field#2", u8::try_from(cont).unwrap()))
    );

    // A name the new harvest no longer mentions keeps its code: extend never removes.
    let mut shrunk = before.clone();
    shrunk.extend(&BTreeMap::new());
    assert_eq!(shrunk, before);
}

#[test]
fn a_full_group_continues_in_the_next_one() {
    let mut cb = Codebook::default();
    let names: BTreeMap<String, String> = (0..300)
        .map(|i| (format!("odoo:m.f{i:03}"), "m.field".to_owned()))
        .collect();
    cb.extend(&names);
    assert_eq!(cb.code_of("odoo:m.f255"), Some(("m.field", 255)));
    assert_eq!(cb.code_of("odoo:m.f256"), Some(("m.field#2", 0)));
    // Later names keep filling the continuation, not the full group.
    let mut more = BTreeMap::new();
    more.insert("odoo:m.zzz".to_owned(), "m.field".to_owned());
    cb.extend(&more);
    assert_eq!(cb.code_of("odoo:m.zzz"), Some(("m.field#2", 44)));
}

#[test]
fn an_observation_never_decides_a_kind() {
    // The pinned harvest: the two methods a body loads as `self._compute_*`
    // stay functions, and that is no longer a disagreement.
    let c = classify(HARVEST).unwrap();
    assert!(c.slag.is_empty(), "{:?}", c.slag);
    for n in [
        "odoo:account_move._compute_name",
        "odoo:account_move._compute_tax_country_id",
    ] {
        assert_eq!(c.groups[n], "account_move.fn");
    }

    // A minimal harvest: a declared field, a method loaded as a callee, an
    // ORM name read off self, and an @api.depends path.
    let h = [
        r#"{"s":"odoo:m.x","p":"rdf:type","o":"ogit:Property"}"#,
        r#"{"s":"odoo:m","p":"has_function","o":"odoo:m._post"}"#,
        r#"{"s":"odoo:m._post","p":"reads_field","o":"odoo:m.x"}"#,
        r#"{"s":"odoo:m._post","p":"reads_field","o":"odoo:m._check"}"#,
        r#"{"s":"odoo:m._post","p":"reads_field","o":"odoo:m.browse"}"#,
        r#"{"s":"odoo:m.total","p":"emitted_by","o":"odoo:m._post"}"#,
        r#"{"s":"odoo:m.total","p":"depends_on","o":"odoo:m.partner_id.country_code"}"#,
        r#"{"s":"odoo:m.total","p":"depends_on","o":"odoo:m.debit_note_ids"}"#,
    ]
    .join("\n");
    let c = classify(&h).unwrap();
    let g = |n: &str| c.groups[n].as_str();
    // Declared and role-derived kinds hold.
    assert_eq!(g("odoo:m.x"), "m.field");
    assert_eq!(g("odoo:m.total"), "m.field");
    assert_eq!(g("odoo:m._post"), "m.fn");
    // Observed only: a referenced member of unknown kind, or a path.
    assert_eq!(g("odoo:m._check"), "m.ref");
    assert_eq!(g("odoo:m.browse"), "m.ref");
    assert_eq!(g("odoo:m.debit_note_ids"), "m.ref");
    assert_eq!(g("odoo:m.partner_id.country_code"), "m.path");
    assert!(c.slag.is_empty());
}

#[test]
fn the_frozen_codebook_keeps_its_historical_field_positions() {
    // The rule change files new names only: every name the old rule put in a
    // field group keeps its line, because extend never moves a known name.
    let before = Codebook::from_tsv(TSV).unwrap();
    let mut again = before.clone();
    again.extend(&classify(HARVEST).unwrap().groups);
    assert_eq!(again, before);
    assert_eq!(
        before.code_of("odoo:account_move.company_id.country_code"),
        Some(("account_move.field", 49))
    );
}

#[test]
fn a_renumbered_or_reordered_line_is_refused() {
    use od_ontology::codebook::CodebookError;
    let ok = "g\t0\ta\ng\t1\tb\nh\t0\tc\n";
    assert!(Codebook::from_tsv(ok).is_ok());
    assert_eq!(
        Codebook::from_tsv("g\t0\ta\ng\t7\tb\n"),
        Err(CodebookError::OutOfOrder(2))
    );
    assert_eq!(
        Codebook::from_tsv("g\t1\tb\ng\t0\ta\n"),
        Err(CodebookError::OutOfOrder(1))
    );
}

#[test]
fn a_name_in_two_groups_is_refused() {
    let h = concat!(
        r#"{"s":"odoo:m.x","p":"target","o":"odoo:n","f":1,"c":1}"#,
        "\n",
        r#"{"s":"odoo:m.x","p":"reads_field","o":"odoo:m.y","f":1,"c":1}"#,
        "\n"
    );
    assert!(matches!(
        classify(h),
        Err(od_ontology::codebook::CodebookError::Conflict(..))
    ));
}
