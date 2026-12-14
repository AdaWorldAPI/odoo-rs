//! G3: masks over append-only codebook positions, not sorted-universe indices.
//!
//! Five witnesses: reordering the request does not move a bit; adding a field
//! does not move a bit (the sorted universe does); a name of the wrong kind
//! gets no bit; a name with no position, or on another page, gets no bit; and
//! a grant minted from the committed codebook equals one minted after a
//! regeneration round trip.

use std::collections::BTreeMap;

use od_ontology::codebook::Codebook;
use od_ontology::field_census::{census, FieldFacts, Standing, MODEL};
use od_ontology::{mint_codebook_mask, mint_mask, CodebookMask, Refusal};

const TSV: &str = include_str!("../../../data/codebook.tsv");
const PAGE_1: &str = "account_move.field";

fn fixture() -> (Codebook, BTreeMap<String, FieldFacts>) {
    (Codebook::from_tsv(TSV).unwrap(), census().fields)
}

fn names(xs: &[&str]) -> Vec<String> {
    xs.iter().map(|&x| x.to_owned()).collect()
}

fn mint(cb: &Codebook, f: &BTreeMap<String, FieldFacts>, present: &[String]) -> CodebookMask {
    mint_codebook_mask(cb, f, MODEL, PAGE_1, present)
}

const GRANT: &[&str] = &["journal_id", "date", "invoice_date", "fiscal_position_id"];

#[test]
fn each_bit_is_the_fields_own_codebook_code() {
    let (cb, f) = fixture();
    let m = mint(&cb, &f, &names(GRANT));
    assert!(m.refused.is_empty(), "{:?}", m.refused);
    let mut want: Vec<u8> = GRANT
        .iter()
        .map(|n| cb.code_of(&format!("{MODEL}.{n}")).unwrap().1)
        .collect();
    want.sort_unstable();
    assert_eq!(m.positions(), want);
}

#[test]
fn reordering_the_request_moves_no_bit() {
    let (cb, f) = fixture();
    let mut rev = names(GRANT);
    rev.reverse();
    let (a, b) = (mint(&cb, &f, &names(GRANT)), mint(&cb, &f, &rev));
    assert_eq!(a.words, b.words);
    assert_eq!(a.positions().len(), GRANT.len());
    // With a refused name in the request, the refusal set is order-free too.
    let mut with_bad = names(GRANT);
    with_bad.push("browse".to_owned());
    let mut bad_first = with_bad.clone();
    bad_first.rotate_right(1);
    let (c, d) = (mint(&cb, &f, &with_bad), mint(&cb, &f, &bad_first));
    assert_eq!(c.words, a.words);
    assert_eq!(c.words, d.words);
    assert_eq!(c.refused.len(), 1);
    assert_eq!(c.refused, d.refused);
}

#[test]
fn adding_a_field_moves_no_bit_where_the_sorted_universe_does() {
    let (cb, f) = fixture();
    let before = mint(&cb, &f, &names(GRANT));

    // Append a new admitted field to the codebook and the census.
    let mut grown = cb.clone();
    let mut new = BTreeMap::new();
    new.insert(format!("{MODEL}.aaa_new"), "account_move.field".to_owned());
    grown.extend(&new);
    let mut f2 = f.clone();
    let mut facts = f["journal_id"].clone();
    facts.name = "aaa_new".to_owned();
    facts.position = grown
        .code_of(&format!("{MODEL}.aaa_new"))
        .map(|(g, c)| (g.to_owned(), c));
    f2.insert("aaa_new".to_owned(), facts);
    assert_eq!(mint(&grown, &f2, &names(GRANT)), before);

    // The sorted universe, by contrast, shifts every later name by one.
    let universe: Vec<String> = f
        .values()
        .filter(|x| x.admitted())
        .map(|x| x.name.clone())
        .collect();
    let mut grown_u = universe.clone();
    grown_u.push("aaa_new".to_owned());
    grown_u.sort();
    assert_ne!(
        mint_mask(&universe, &names(GRANT)),
        mint_mask(&grown_u, &names(GRANT)),
        "control: the sorted-universe minter is not stable under addition"
    );
}

#[test]
fn a_name_of_the_wrong_kind_gets_no_bit() {
    let (cb, f) = fixture();
    let bad = ["browse", "company_id.country_code", "_check_total_amount"];
    let m = mint(&cb, &f, &names(&bad));
    assert!(m.positions().is_empty(), "{:?}", m.positions());
    for (n, r) in &m.refused {
        assert_eq!(
            *r,
            Refusal::NotAdmitted(Standing::OtherRepresentation),
            "{n}"
        );
        // Each holds a real page-1 code: the refusal is admission, not absence.
        assert_eq!(
            cb.code_of(&format!("{MODEL}.{n}")).unwrap().0,
            PAGE_1,
            "{n}"
        );
    }
    assert_eq!(m.refused.len(), bad.len());
}

#[test]
fn an_unknown_or_off_page_name_gets_no_bit() {
    let (cb, f) = fixture();
    let m = mint(
        &cb,
        &f,
        &names(&["no_such_field", "partner_id", "journal_id"]),
    );
    assert_eq!(
        m.refused,
        vec![
            ("no_such_field".to_owned(), Refusal::NoPosition),
            (
                "partner_id".to_owned(),
                Refusal::OtherPage("account_move.field#2".to_owned())
            ),
        ]
    );
    let journal = cb.code_of(&format!("{MODEL}.journal_id")).unwrap().1;
    assert_eq!(m.positions(), vec![journal]);
}

#[test]
fn a_grant_survives_a_codebook_regeneration_round_trip() {
    let (cb, f) = fixture();
    let again = Codebook::from_tsv(&cb.to_tsv("round trip")).unwrap();
    let all_page1: Vec<String> = f
        .values()
        .filter(|x| x.admitted() && x.position.as_ref().is_some_and(|(g, _)| g == PAGE_1))
        .map(|x| x.name.clone())
        .collect();
    let a = mint(&cb, &f, &all_page1);
    let b = mint(&again, &f, &all_page1);
    assert_eq!(a, b);
    assert!(a.refused.is_empty());
    assert_eq!(a.positions().len(), all_page1.len());
}

#[cfg(feature = "fieldmask")]
#[test]
fn the_contract_mask_carries_the_same_bits() {
    let (cb, f) = fixture();
    let m = mint(&cb, &f, &names(GRANT));
    let wide = od_ontology::codebook_wide_mask(&m, PAGE_1).expect("minted over page 1");
    for c in 0u8..=255 {
        assert_eq!(wide.has(c), m.words.is_set(usize::from(c)), "code {c}");
    }
    assert_eq!(wide.count(), m.words.popcount());
}

#[cfg(feature = "fieldmask")]
#[test]
fn a_mask_is_never_bound_to_another_page() {
    let (cb, f) = fixture();
    let page2 = mint_codebook_mask(
        &cb,
        &f,
        MODEL,
        "account_move.field#2",
        &names(&["partner_id"]),
    );
    assert_eq!(page2.positions().len(), 1, "partner_id is on page 2");
    // Its bit at code 60 would name another field on page 1: refused.
    assert_eq!(
        od_ontology::codebook_wide_mask(&page2, PAGE_1),
        Err(od_ontology::BasisMismatch {
            minted: "account_move.field#2".to_owned(),
            basis: PAGE_1.to_owned(),
        })
    );
    assert!(od_ontology::codebook_wide_mask(&page2, "account_move.field#2").is_ok());
}
