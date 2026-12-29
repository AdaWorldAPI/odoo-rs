//! The tables of `harvest/registry` for the addons that a database has.
//!
//! They are Odoo's registry with `account` and what it brings along. An addon
//! that Odoo installs with it in some countries only adds fields and changes a
//! few: those are kept as the difference between two exports, and applied where
//! the database has the addon.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use od_orm::{Registry, Triggers};

/// The addons whose fields [`crate::PEPPOL`] has. Odoo installs both together.
const PEPPOL: [&str; 2] = ["account_peppol", "account_peppol_response"];

pub(crate) struct Tables {
    fields: String,
    models: String,
    checks: String,
    deletions: String,
    pub(crate) triggers: Triggers,
}

impl Tables {
    fn new(diff: &str) -> Result<Self, String> {
        let table = |name, text| patched(name, text, diff);
        Ok(Self {
            fields: table("fields.tsv", crate::FIELDS)?,
            models: table("models.tsv", crate::MODELS)?,
            checks: table("constraints.tsv", crate::CHECKS)?,
            deletions: table("ondelete.tsv", crate::DELETIONS)?,
            triggers: Triggers::parse(&table("triggers.tsv", crate::TRIGGERS)?)?,
        })
    }

    pub(crate) fn registry(&self) -> Result<Registry, String> {
        Registry::parse(&self.fields, &self.models, &self.checks, &self.deletions)
    }
}

/// The tables for these addons, which are read once.
pub(crate) fn of(installed: &BTreeSet<String>) -> Result<&'static Tables, String> {
    static WITHOUT: OnceLock<Result<Tables, String>> = OnceLock::new();
    static WITH: OnceLock<Result<Tables, String>> = OnceLock::new();
    let tables = match PEPPOL.map(|addon| installed.contains(addon)) {
        [false, _] => WITHOUT.get_or_init(|| Tables::new("")),
        [true, true] => WITH.get_or_init(|| Tables::new(crate::PEPPOL)),
        [true, false] => return Err("account_peppol without account_peppol_response".to_owned()),
    };
    tables.as_ref().map_err(Clone::clone)
}

/// A table with its part of a `diff -U0`, whose headers name the tables.
fn patched(name: &str, text: &str, diff: &str) -> Result<String, String> {
    let mut old = text.lines();
    let (mut out, mut at, mut ours) = (String::with_capacity(text.len()), 0, false);
    let mut add = |line: &str| {
        out.push_str(line);
        out.push('\n');
    };
    for line in diff.lines() {
        let wrong = || format!("{name} is no longer what the difference is to: {line}");
        if let Some(table) = line.strip_prefix("--- ") {
            ours = table == name;
        } else if !ours || line.starts_with("+++ ") {
        } else if let Some(hunk) = line.strip_prefix("@@ -") {
            let from = hunk.split(' ').next().ok_or_else(wrong)?;
            let (first, count) = from.split_once(',').unwrap_or((from, "1"));
            let first: usize = first.parse().map_err(|_| wrong())?;
            // With nothing taken away it is the line before.
            let before = if count == "0" { first } else { first - 1 };
            while at < before {
                add(old.next().ok_or_else(wrong)?);
                at += 1;
            }
        } else if let Some(gone) = line.strip_prefix('-') {
            if old.next() != Some(gone) {
                return Err(wrong());
            }
            at += 1;
        } else if let Some(new) = line.strip_prefix('+') {
            add(new);
        }
    }
    old.for_each(add);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(addons: &[&str]) -> Result<Registry, String> {
        of(&addons.iter().map(|a| (*a).to_owned()).collect())?.registry()
    }

    #[test]
    fn a_database_has_the_fields_of_its_addons() {
        let (without, both) = (with(&["account"]).unwrap(), with(&PEPPOL).unwrap());
        let sent = |r: &Registry| r.field("account.move", "peppol_is_sent").is_some();
        assert_eq!((sent(&without), sent(&both)), (false, true));
        // A field that is there without it, and then follows another as well.
        let button = |r: &Registry| {
            let field = r.field("account.move", "show_reset_to_draft_button");
            field.expect("a field").depends.len()
        };
        assert_eq!(button(&both), button(&without) + 1);
        // What stood behind the difference still does.
        for registry in [&without, &both] {
            assert!(registry
                .field("validate.account.move", "move_ids")
                .is_some());
        }
        assert!(with(&PEPPOL[..1]).is_err());
    }

    #[test]
    fn a_difference_to_another_table_is_an_error() {
        let diff = "--- t.tsv\n+++ t.tsv\n@@ -1,0 +2 @@\n+x\n@@ -3 +4 @@\n-c\n+d\n";
        assert_eq!(
            patched("t.tsv", "a\nb\nc\ne\n", diff).unwrap(),
            "a\nx\nb\nd\ne\n"
        );
        assert_eq!(patched("u.tsv", "a\n", diff).unwrap(), "a\n");
        assert!(patched("t.tsv", "a\nb\ne\nc\n", diff).is_err());
        assert!(patched("t.tsv", "a\n", diff).is_err());
    }
}
