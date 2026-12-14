//! View-stratum seam — mint `FieldMask`-ready projections from REAL Odoo
//! `ir.ui.view` records (E-MIRROR-EXTERNALIZATION, mirror of D-AR-3.5).
//!
//! # The seam
//!
//! Odoo externalizes its views as `ir.ui.view` XML records. A view is a
//! **field-projection of a model** — exactly what lance-graph's
//! `ClassView × FieldMask` expresses. This module is the *harvest side* of
//! that seam: it scans real view XML, splits the referenced fields into
//! this-model fields vs comodel hops, and mints the projection as plain
//! bit-words.
//!
//! `account.move` carries well over 64 fields, which is WHY the lance-graph
//! `FieldMask` >64 ceiling is lifted by `WideFieldMask` (lance-graph #651, MERGED
//! 2026-07-06): `Repr::Small(u64)`/`Repr::Wide(Box<[u64]>)`, bit N = logical field N.
//! [`MaskWords`] is deliberately **NOT** that contract type — it is the
//! harvest-side artifact the widened `FieldMask` will consume: plain
//! `Vec<u64>` bit-words, LSB-first within each word, word `i` covering
//! universe indices `[64·i, 64·i + 64)`.
//!
//! # Deliberately NOT an XML parser
//!
//! This is a hand-rolled tag scanner, not a general XML parser — zero new
//! deps by design. The Odoo view XML in-repo is well-formed, and this is a
//! harvest probe: the scanner handles exactly what real `ir.ui.view` records
//! contain (tags spanning lines, quoted attribute values, `<!-- -->`
//! comments, self-closing elements). It does not handle CDATA, processing
//! instructions, or malformed markup, and it does not need to.
//!
//! # Field stratification inside `arch`
//!
//! Inside a view's `<field name="arch">` payload, `<field name="X">`
//! elements come in two strata:
//!
//! * **top-level** — not nested inside another `<field>` element's subtree:
//!   a field of *this* view's model → [`ViewFields::fields`] (document
//!   order, first-occurrence dedup).
//! * **nested** — inside another field's subtree (e.g.
//!   `<field name="invoice_line_ids">` embedding `<field name="quantity"/>`):
//!   a field of the **comodel**, not this model →
//!   [`ViewFields::relation_hops`] as `(outer_field, inner_field)`
//!   (first-occurrence dedup, mirroring the `fields` rule).
//!
//! The `ir.ui.view` metadata fields themselves (`name`, `model`,
//! `inherit_id`, the `arch` wrapper, …) are record plumbing, never counted.

use std::collections::BTreeSet;

use crate::triple::{is_cross_record, member_of, model_of, Triple};

/// The field-projection harvested from ONE `ir.ui.view` record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewFields {
    /// The view's `<field name="name">` text (e.g. `account.move.form`).
    pub view_name: String,
    /// The view's `<field name="model">` text (e.g. `account.move`).
    pub model: String,
    /// Top-level arch fields — fields of *this* model, document order,
    /// first-occurrence dedup.
    pub fields: Vec<String>,
    /// `(outer_field, inner_field)` pairs for fields nested inside another
    /// field's subtree — the inner field belongs to the outer field's
    /// comodel. First-occurrence dedup, document order.
    pub relation_hops: Vec<(String, String)>,
}

/// The minted projection bits — the harvest artifact the widened
/// lance-graph-contract `FieldMask` consumes. Deliberately NOT that type
/// (`WideFieldMask`, lance-graph #651/#653 — merged; wiring `MaskWords` onto
/// it is now DONE — see [`mint_wide_mask`], behind the `fieldmask` feature);
/// this is the wire-plain shape: LSB-first within each `u64`, word `i`
/// covers universe indices `[64·i, 64·i + 64)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaskWords(pub Vec<u64>);

impl MaskWords {
    /// Number of set bits across all words.
    #[must_use]
    pub fn popcount(&self) -> u32 {
        self.0.iter().map(|w| w.count_ones()).sum()
    }

    /// Whether universe index `i` is set. Out-of-range indices read as
    /// unset (the mask is conceptually zero-extended).
    #[must_use]
    pub fn is_set(&self, i: usize) -> bool {
        self.0.get(i / 64).is_some_and(|w| (w >> (i % 64)) & 1 == 1)
    }
}

/// Mint the projection mask: bit `i` is set iff `universe[i]` ∈ `present`.
///
/// Positions are sorted-universe indices: they move when a declaration is
/// added. Harvest-side parity only; never an authorization basis (use
/// [`mint_codebook_mask`]).
/// Yields `universe.len().div_ceil(64)` words (zero words for an empty
/// universe). Names in `present` that are not in `universe` simply don't
/// set a bit — the caller reports that gap, this function doesn't hide it.
#[must_use]
pub fn mint_mask(universe: &[String], present: &[String]) -> MaskWords {
    let present_set: BTreeSet<&str> = present.iter().map(String::as_str).collect();
    let mut words = vec![0u64; universe.len().div_ceil(64)];
    for (i, field) in universe.iter().enumerate() {
        if present_set.contains(field.as_str()) {
            if let Some(word) = words.get_mut(i / 64) {
                *word |= 1u64 << (i % 64);
            }
        }
    }
    MaskWords(words)
}

// ── Codebook positions (G3) ─────────────────────────────────────────────
//
// `mint_mask` / `field_universe` place bit N at the Nth name of a sorted
// universe: adding or reordering a declaration moves every later bit, so a
// grant minted yesterday names different fields today. `mint_codebook_mask`
// places each field at its append-only codebook code instead (EXO-471:
// identity is (class, revision, position)), and only for names the field
// census admits. The sorted-universe minters stay for their existing parity
// tests; new authorization paths use this one.

/// Why a requested name got no bit in a [`CodebookMask`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The name has no codebook position.
    NoPosition,
    /// The name is positioned on another codebook page.
    OtherPage(String),
    /// The name is positioned, but the field census does not admit it.
    NotAdmitted(crate::field_census::Standing),
}

/// A mask over one codebook page: bit `c` is the field at code `c`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodebookMask {
    /// The codebook group the bits address.
    pub page: String,
    /// Four 64-bit words covering codes 0..=255, LSB-first.
    pub words: MaskWords,
    /// Requested names that got no bit, with the reason.
    pub refused: Vec<(String, Refusal)>,
}

impl CodebookMask {
    /// The set codes, ascending.
    #[must_use]
    pub fn positions(&self) -> Vec<u8> {
        (0u8..=255)
            .filter(|&c| self.words.is_set(usize::from(c)))
            .collect()
    }
}

/// Mints the mask of `present` over codebook page `page`: a name gets the bit
/// at its codebook code if it sits on `page` and the census admits it.
/// Everything else is listed in [`CodebookMask::refused`], never dropped.
/// `model` is the corpus prefix (`odoo:account_move`).
#[must_use]
pub fn mint_codebook_mask(
    cb: &crate::codebook::Codebook,
    facts: &std::collections::BTreeMap<String, crate::field_census::FieldFacts>,
    model: &str,
    page: &str,
    present: &[String],
) -> CodebookMask {
    use crate::field_census::{FieldFacts, Standing};
    let mut words = vec![0u64; 4];
    let mut refused = Vec::new();
    for name in present {
        let standing = facts
            .get(name)
            .map_or(Standing::AwaitingEvidence, FieldFacts::standing);
        match cb.code_of(&format!("{model}.{name}")) {
            None => refused.push((name.clone(), Refusal::NoPosition)),
            Some(_) if standing != Standing::Admitted => {
                refused.push((name.clone(), Refusal::NotAdmitted(standing)));
            }
            Some((g, _)) if g != page => {
                refused.push((name.clone(), Refusal::OtherPage(g.to_owned())));
            }
            Some((_, code)) => {
                let c = usize::from(code);
                words[c / 64] |= 1u64 << (c % 64);
            }
        }
    }
    CodebookMask {
        page: page.to_owned(),
        words: MaskWords(words),
        refused,
    }
}

/// The mask was minted over another codebook page than the basis the caller
/// binds it to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasisMismatch {
    /// The page the bits address.
    pub minted: String,
    /// The page the caller binds them to.
    pub basis: String,
}

/// The contract-typed mask of the same bits, for the registered basis `basis`.
///
/// A `WideFieldMask` carries no page: bit `c` means "the field at code `c` of
/// whatever basis the receiver supplies". So the caller names the basis it
/// will hand the mask to, and a mask minted over another page is refused
/// rather than reinterpreted (EXO-619: the bits only mean something against
/// their basis).
///
/// # Errors
///
/// [`BasisMismatch`] when `m.page != basis`.
#[cfg(feature = "fieldmask")]
pub fn codebook_wide_mask(
    m: &CodebookMask,
    basis: &str,
) -> Result<lance_graph_contract::WideFieldMask, BasisMismatch> {
    if m.page != basis {
        return Err(BasisMismatch {
            minted: m.page.clone(),
            basis: basis.to_owned(),
        });
    }
    Ok(lance_graph_contract::WideFieldMask::from_positions(
        &m.positions(),
    ))
}

/// The model's ordered field universe from the SPO corpus: the member names
/// of `odoo:<model>.<field>` subjects typed `rdf:type ogit:Property`, in
/// sorted (`BTreeSet`) order. Dotted (cross-record) members are excluded —
/// the universe is the model's *direct* fields.
#[must_use]
pub fn field_universe(triples: &[Triple], model: &str) -> Vec<String> {
    let mut set: BTreeSet<String> = BTreeSet::new();
    for t in triples {
        if t.p == "rdf:type" && t.o == "ogit:Property" && model_of(&t.s) == model {
            if let Some(member) = member_of(&t.s) {
                if !is_cross_record(member) {
                    set.insert(member.to_string());
                }
            }
        }
    }
    set.into_iter().collect()
}

/// Harvest every `ir.ui.view` record in an XML document (or fragment) into
/// [`ViewFields`]. Records whose `model=` attribute is not `ir.ui.view` are
/// skipped wholesale.
#[must_use]
pub fn extract_view_fields(xml: &str) -> Vec<ViewFields> {
    let mut out = Vec::new();
    let mut cur: Option<RecordScan> = None;
    let mut pos = 0;

    while let Some(tok) = next_tag(xml, pos) {
        pos = tok.end;
        let tag = tok.text;

        let Some(rec) = cur.as_mut() else {
            if is_open(tag, "record")
                && !is_self_closing(tag)
                && attr_value(tag, "model") == Some("ir.ui.view")
            {
                cur = Some(RecordScan::default());
            }
            continue;
        };

        if rec.in_arch {
            if is_open(tag, "field") {
                let name = attr_value(tag, "name").unwrap_or_default().to_string();
                if let Some(outer) = rec.stack.last() {
                    let hop = (outer.clone(), name.clone());
                    if !rec.hops.contains(&hop) {
                        rec.hops.push(hop);
                    }
                } else if !rec.fields.contains(&name) {
                    rec.fields.push(name.clone());
                }
                if !is_self_closing(tag) {
                    rec.stack.push(name);
                }
            } else if is_close(tag, "field") && rec.stack.pop().is_none() {
                // The close with an empty stack is the arch wrapper's own.
                rec.in_arch = false;
            }
            continue;
        }

        // Outside arch: metadata fields + record close.
        if is_close(tag, "field") {
            if let Some((slot, text_start)) = rec.pending.take() {
                let text = xml
                    .get(text_start..tok.start)
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                match slot {
                    MetaSlot::ViewName => rec.view_name = text,
                    MetaSlot::Model => rec.model = text,
                }
            }
        } else if is_open(tag, "field") {
            rec.pending = None;
            if !is_self_closing(tag) {
                match attr_value(tag, "name") {
                    Some("arch") => rec.in_arch = true,
                    Some("name") => rec.pending = Some((MetaSlot::ViewName, tok.end)),
                    Some("model") => rec.pending = Some((MetaSlot::Model, tok.end)),
                    _ => {}
                }
            }
        } else if is_close(tag, "record") {
            let done = cur.take().unwrap_or_default();
            out.push(ViewFields {
                view_name: done.view_name,
                model: done.model,
                fields: done.fields,
                relation_hops: done.hops,
            });
        } else {
            // Any other tag interrupts a pending simple-text capture.
            rec.pending = None;
        }
    }

    out
}

/// Which record-metadata text field a pending capture targets.
#[derive(Debug, Clone, Copy)]
enum MetaSlot {
    ViewName,
    Model,
}

/// In-flight scan state for one `ir.ui.view` record.
#[derive(Debug, Default)]
struct RecordScan {
    view_name: String,
    model: String,
    fields: Vec<String>,
    hops: Vec<(String, String)>,
    /// `<field>` nesting stack inside arch (names of open field elements).
    stack: Vec<String>,
    in_arch: bool,
    /// A metadata text capture in flight: which slot + the byte offset
    /// where the open tag ended (text runs from there to the close tag).
    pending: Option<(MetaSlot, usize)>,
}

/// One scanned tag: `[start, end)` byte span and the tag text including
/// both angle brackets. Comments are skipped, not yielded.
struct TagToken<'a> {
    start: usize,
    end: usize,
    text: &'a str,
}

/// Find the next tag at or after byte offset `from`. Skips `<!-- -->`
/// comments and honors quoted attribute values (a `>` inside quotes does
/// not terminate the tag). Returns `None` at end of input or on an
/// unterminated construct (well-formedness caveat above).
fn next_tag(xml: &str, mut from: usize) -> Option<TagToken<'_>> {
    let bytes = xml.as_bytes();
    loop {
        let start = from + xml.get(from..)?.find('<')?;
        if xml[start..].starts_with("<!--") {
            from = start + xml[start..].find("-->")? + 3;
            continue;
        }
        let mut quote: Option<u8> = None;
        let mut j = start + 1;
        while j < bytes.len() {
            let c = bytes[j];
            if let Some(q) = quote {
                if c == q {
                    quote = None;
                }
            } else if c == b'"' || c == b'\'' {
                quote = Some(c);
            } else if c == b'>' {
                return Some(TagToken {
                    start,
                    end: j + 1,
                    text: &xml[start..=j],
                });
            }
            j += 1;
        }
        return None;
    }
}

/// Whether `tag` opens element `elem` (`<elem …>` / `<elem>` / `<elem/>`),
/// without matching longer names (`<field` must not match `<fieldset`).
fn is_open(tag: &str, elem: &str) -> bool {
    tag.strip_prefix('<')
        .and_then(|t| t.strip_prefix(elem))
        .is_some_and(|rest| rest.starts_with([' ', '\t', '\n', '\r', '/', '>']))
}

/// Whether `tag` closes element `elem` (`</elem>`).
fn is_close(tag: &str, elem: &str) -> bool {
    tag.strip_prefix("</")
        .and_then(|t| t.strip_prefix(elem))
        .is_some_and(|rest| rest.trim_start() == ">")
}

/// Whether `tag` is self-closing (`… />`).
fn is_self_closing(tag: &str) -> bool {
    tag.trim_end_matches('>').trim_end().ends_with('/')
}

/// The value of `attr="…"` inside a tag's text, requiring a whitespace
/// boundary before the attribute name so `name=` never matches
/// `inverse_name=`.
fn attr_value<'a>(tag: &'a str, attr: &str) -> Option<&'a str> {
    let pat = format!("{attr}=\"");
    let mut search = 0;
    while let Some(rel) = tag.get(search..)?.find(&pat) {
        let pos = search + rel;
        let val_start = pos + pat.len();
        let bounded = tag[..pos]
            .chars()
            .next_back()
            .is_some_and(char::is_whitespace);
        if bounded {
            let len = tag.get(val_start..)?.find('"')?;
            return tag.get(val_start..val_start + len);
        }
        search = val_start;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINI: &str = r#"
        <odoo>
          <record id="not_a_view" model="ir.actions.act_window">
            <field name="name">ignored</field>
          </record>
          <record id="v" model="ir.ui.view">
            <field name="name">demo.form</field>
            <field name="model">demo.model</field>
            <field name="arch" type="xml">
              <form>
                <!-- a comment with <field name="ghost"/> inside -->
                <field name="alpha"/>
                <field name="alpha"/>
                <field name="line_ids">
                  <list>
                    <field name="qty"/>
                    <field name="qty"/>
                  </list>
                </field>
                <field name="beta" invisible="state != 'draft'"/>
              </form>
            </field>
          </record>
        </odoo>
    "#;

    #[test]
    fn mini_view_parses_with_strata() {
        let views = extract_view_fields(MINI);
        assert_eq!(views.len(), 1, "non-view record must be skipped");
        let v = &views[0];
        assert_eq!(v.view_name, "demo.form");
        assert_eq!(v.model, "demo.model");
        assert_eq!(v.fields, vec!["alpha", "line_ids", "beta"]);
        assert_eq!(
            v.relation_hops,
            vec![("line_ids".to_string(), "qty".to_string())]
        );
    }

    #[test]
    fn mask_roundtrip_small() {
        let universe: Vec<String> = (0..70).map(|i| format!("f{i:02}")).collect();
        let present = vec!["f00".to_string(), "f63".to_string(), "f69".to_string()];
        let mask = mint_mask(&universe, &present);
        assert_eq!(mask.0.len(), 2);
        assert_eq!(mask.popcount(), 3);
        assert!(mask.is_set(0) && mask.is_set(63) && mask.is_set(69));
        assert!(!mask.is_set(1) && !mask.is_set(64) && !mask.is_set(9999));
    }

    #[test]
    fn attr_value_respects_word_boundary() {
        let tag = r#"<field inverse_name="move_id" name="line_ids">"#;
        assert_eq!(attr_value(tag, "name"), Some("line_ids"));
    }
}

// ── Wide-mask convergence (behind `fieldmask`) ──────────────────────────
//
// The follow-up named above: mint the contract-typed
// `lance_graph_contract::WideFieldMask` directly from the same
// universe/present inputs `mint_mask` already consumes, so the two minters
// can never disagree on which fields count. `MaskWords` remains the
// dep-free harvest artifact for callers who don't want the contract dep;
// `mint_wide_mask` is the typed projection for callers who do.

/// Positions in [`WideFieldMask`](lance_graph_contract::WideFieldMask) are
/// `u8`, so a mask can address at most 256 fields. The doctrine (lance-graph
/// #651 body) is explicit: capacity beyond 256 is headroom, never license —
/// a class whose universe genuinely exceeds 256 fields is an OGAR-SOC
/// (separation-of-concerns) split signal, not a case to widen the mask type
/// further. [`mint_wide_mask`] refuses loudly rather than silently
/// truncating or wrapping such a universe.
#[cfg(feature = "fieldmask")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WideMaskError {
    /// `universe.len()` exceeded the 256-position cap that `u8` positions
    /// impose on [`WideFieldMask`](lance_graph_contract::WideFieldMask).
    UniverseExceedsSocCap {
        /// The offending universe size.
        fields: usize,
    },
}

#[cfg(feature = "fieldmask")]
impl std::fmt::Display for WideMaskError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UniverseExceedsSocCap { fields } => write!(
                f,
                "universe of {fields} fields exceeds the 256-field WideFieldMask cap \
                 (u8 positions) — this is an OGAR-SOC split signal, not a mask to widen further"
            ),
        }
    }
}

#[cfg(feature = "fieldmask")]
impl std::error::Error for WideMaskError {}

/// Mint the projection as a contract-typed
/// [`WideFieldMask`](lance_graph_contract::WideFieldMask): bit `i` is set iff
/// `universe[i]` ∈ `present` — the exact same membership rule
/// [`mint_mask`] uses, so the two minters can never disagree on which fields
/// count. Positions are the sorted-universe index (`u8`), mirroring
/// [`MaskWords`]'s "word `i` covers universe indices `[64·i, 64·i + 64)`"
/// convention: bit N in either type names the same logical field N.
///
/// # Errors
///
/// Returns [`WideMaskError::UniverseExceedsSocCap`] if `universe.len() > 256`
/// — `WideFieldMask` positions are `u8`, so a larger universe cannot be
/// addressed at all. This is a loud refusal, never a silent drop.
#[cfg(feature = "fieldmask")]
pub fn mint_wide_mask(
    universe: &[String],
    present: &[String],
) -> Result<lance_graph_contract::WideFieldMask, WideMaskError> {
    // Council Q6 follow-up (lance-graph #669): the domain-blind membership +
    // 256-SOC-cap logic now lives ONCE upstream as a ClassView brick
    // (`WideFieldMask::from_universe_present`), so this consumer delegates
    // instead of re-implementing the positions loop — the two minters can no
    // longer disagree by construction. We keep `WideMaskError` as the
    // crate-local error shape (and `MaskWords` as the dep-free harvest-side
    // artifact), mapping the contract's cap error onto it.
    let universe_refs: Vec<&str> = universe.iter().map(String::as_str).collect();
    let present_refs: Vec<&str> = present.iter().map(String::as_str).collect();
    lance_graph_contract::class_view::WideFieldMask::from_universe_present(
        &universe_refs,
        &present_refs,
    )
    .map_err(|e| match e {
        lance_graph_contract::class_view::WideMaskCapError::UniverseExceedsSocCap { fields } => {
            WideMaskError::UniverseExceedsSocCap { fields }
        }
    })
}

#[cfg(all(test, feature = "fieldmask"))]
#[allow(clippy::cast_possible_truncation)] // bounded test fixtures, universe < 256
mod fieldmask_tests {
    use super::*;

    #[test]
    fn wide_mask_rejects_universe_over_256() {
        let universe: Vec<String> = (0..257).map(|i| format!("f{i:03}")).collect();
        let err = mint_wide_mask(&universe, &[]).unwrap_err();
        assert_eq!(err, WideMaskError::UniverseExceedsSocCap { fields: 257 });
    }

    #[test]
    fn wide_mask_agrees_with_mask_words() {
        let universe: Vec<String> = (0..70).map(|i| format!("f{i:02}")).collect();
        let present = vec!["f00".to_string(), "f63".to_string(), "f69".to_string()];
        let words = mint_mask(&universe, &present);
        let wide = mint_wide_mask(&universe, &present).expect("universe within cap");
        assert_eq!(wide.count(), words.popcount());
        for i in 0..universe.len() {
            assert_eq!(wide.has(i as u8), words.is_set(i));
        }
    }
}
