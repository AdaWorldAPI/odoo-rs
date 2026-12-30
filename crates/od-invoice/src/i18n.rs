//! Odoo's texts in other languages, as its source has them.

use std::collections::HashMap;
use std::sync::OnceLock;

/// Those of its code by module, and those of its templates and views by their key.
const TEXTS: [&str; 3] = [
    include_str!("../../../harvest/i18n.tsv"),
    include_str!("../../../harvest/qweb/texts.tsv"),
    include_str!("../../../harvest/views/account_move_buttons.tsv"),
];

/// The rows of the tables: module, template or view, term, languages, translation.
fn rows() -> impl Iterator<Item = Option<(&'static str, String, &'static str, String)>> {
    let rows = |table: &'static str| table.lines().filter(|line| !line.starts_with('#')).skip(1);
    TEXTS.into_iter().flat_map(rows).map(|line| {
        let mut cells = line.split('\t');
        let mut next = || cells.next();
        let (module, term, languages, text) = (next()?, next()?, next()?, next()?);
        let plain = |text| serde_json::from_str::<String>(text).ok();
        Some((module, plain(term)?, languages, plain(text)?))
    })
}

/// The terms of a module or template, each with its languages and what they say.
type Terms = HashMap<String, Vec<(&'static str, String)>>;

/// A term of a module or template in a language, when that has it.
pub(crate) fn text(module: &str, language: &str, term: &str) -> Option<&'static str> {
    static KNOWN: OnceLock<HashMap<&'static str, Terms>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| {
        let mut all: HashMap<_, Terms> = HashMap::new();
        for (module, term, languages, text) in rows().flatten() {
            let of_module = all.entry(module).or_default();
            of_module.entry(term).or_default().push((languages, text));
        }
        all
    });
    let texts = known.get(module)?.get(term)?;
    let has = |languages: &str| languages.split(',').any(|known| known == language);
    let (_, text) = texts.iter().find(|(languages, _)| has(languages))?;
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without its row a text would stay English and nobody would know, so
    /// `scripts/oracle/export_terms.py` runs after the slice has got another.
    #[test]
    fn every_term_was_looked_for() {
        let terms = include_str!("../../../harvest/lower/odoo.terms.tsv");
        let known: std::collections::HashSet<_> =
            rows().flatten().map(|(of, term, ..)| (of, term)).collect();
        let terms = terms.lines().filter(|line| !line.starts_with('#'));
        let missing: Vec<_> = terms
            .filter(|line| {
                let (module, term) = line.split_once('\t').unwrap();
                let addon = module.strip_prefix("odoo.addons.");
                let addon = addon.map_or("base", |rest| rest.split('.').next().unwrap());
                !known.contains(&(addon, serde_json::from_str(term).unwrap()))
            })
            .collect();
        assert!(missing.is_empty(), "{missing:#?}");
    }

    #[test]
    fn a_term_has_a_text_in_each_language_that_odoo_has() {
        assert!(rows().all(|row| row.is_some()));
        let term = "Reversal of: %s";
        assert_eq!(text("account", "fr_FR", term), Some("Extourne de : %s"));
        assert_eq!(
            text("account", "de_DE", term),
            text("account", "de_CH", term)
        );
        assert_eq!(text("account", "fr", term), None);
        assert_eq!(text("base", "fr_FR", term), None);
        assert_eq!(text("account", "fr_FR", "No such term"), None);
        let label = |language| text("web.external_layout_standard", language, "Tax ID");
        assert_eq!(label("fr_FR"), Some("N° TVA"));
        assert_eq!(label("en_US"), None);
    }
}
