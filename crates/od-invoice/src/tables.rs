//! The tables of `harvest/registry` for the addons that a database has.
//!
//! They are Odoo's registry with `account` and what it brings along. An addon
//! that Odoo installs with it in some countries only adds fields and changes a
//! few: those are kept as the difference between two exports, and applied where
//! the database has the addon.

use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock};

use od_orm::{Registry, Triggers};

/// The addons whose fields [`crate::PEPPOL`] has. Odoo installs both together.
const PEPPOL: [&str; 2] = ["account_peppol", "account_peppol_response"];
/// The addon that [`crate::DIN5008`] is of.
const DIN5008: &str = "l10n_din5008";

pub(crate) struct Tables {
    /// Every session has the same one, unless its database has fields of its own.
    registry: Arc<Registry>,
    pub(crate) triggers: Triggers,
}

impl Tables {
    /// With some differences to Odoo's tables, and then with some to what came of that.
    fn new(diffs: &[&[&str]]) -> Result<Self, String> {
        let table = |name, text: &str| {
            let mut of = diffs.iter();
            of.try_fold(text.to_owned(), |text, diffs| patched(name, &text, diffs))
        };
        Ok(Self {
            registry: Arc::new(Registry::parse(
                &table("fields.tsv", crate::FIELDS)?,
                &table("models.tsv", crate::MODELS)?,
                &table("constraints.tsv", crate::CHECKS)?,
                &table("ondelete.tsv", crate::DELETIONS)?,
            )?),
            triggers: Triggers::parse(&table("triggers.tsv", crate::TRIGGERS)?)?,
        })
    }

    pub(crate) fn registry(&self) -> Arc<Registry> {
        Arc::clone(&self.registry)
    }
}

/// The tables for these addons, which are read once.
pub(crate) fn of(installed: &BTreeSet<String>) -> Result<&'static Tables, String> {
    static WITH: [OnceLock<Result<Tables, String>>; 12] = [const { OnceLock::new() }; 12];
    let has = |addon: &str| installed.contains(addon);
    let peppol = match PEPPOL.map(has) {
        [true, false] => return Err("account_peppol without account_peppol_response".to_owned()),
        [peppol, _] => peppol,
    };
    let din = has(DIN5008);
    // Belgium has the checks of VAT numbers, and a rule of its own besides.
    let vat = match (has("l10n_be"), has("base_vat")) {
        (true, _) => 2,
        (false, true) => 1,
        (false, false) => 0,
    };
    let tables = &WITH[usize::from(peppol) + 2 * usize::from(din) + 4 * vat];
    let tables = tables.get_or_init(|| {
        let of = |without, with| if peppol { with } else { without };
        let mut then = Vec::new();
        if din {
            then.push(of(crate::DIN5008, crate::DIN5008_WITH_PEPPOL));
        }
        match vat {
            2 => then.push(of(crate::BELGIUM, crate::BELGIUM_WITH_PEPPOL)),
            1 => then.push(of(crate::VAT, crate::VAT_WITH_PEPPOL)),
            _ => {}
        }
        let first: &[&str] = if peppol { &[crate::PEPPOL] } else { &[] };
        Tables::new(&[first, &then])
    });
    tables.as_ref().map_err(Clone::clone)
}

/// What a `diff -U0` has in one place: how many lines stay before it, those that
/// go and those that come.
#[derive(Default)]
struct Hunk<'a> {
    before: usize,
    gone: Vec<&'a str>,
    new: Vec<&'a str>,
}

/// The part of a difference that is of one table. Its headers name the tables.
fn hunks<'a>(name: &str, diff: &'a str) -> Result<Vec<Hunk<'a>>, String> {
    let (mut hunks, mut ours) = (Vec::<Hunk>::new(), false);
    for line in diff.lines() {
        let wrong = || format!("no difference of {name}: {line}");
        if let Some(table) = line.strip_prefix("--- ") {
            ours = table == name;
        } else if !ours || line.starts_with("+++ ") {
        } else if let Some(hunk) = line.strip_prefix("@@ -") {
            let from = hunk.split(' ').next().ok_or_else(wrong)?;
            let (first, count) = from.split_once(',').unwrap_or((from, "1"));
            let first: usize = first.parse().map_err(|_| wrong())?;
            hunks.push(Hunk {
                // With nothing taken away it is the line before.
                before: if count == "0" { first } else { first - 1 },
                ..Hunk::default()
            });
        } else {
            let hunk = hunks.last_mut().ok_or_else(wrong)?;
            if let Some(gone) = line.strip_prefix('-') {
                hunk.gone.push(gone);
            } else if let Some(new) = line.strip_prefix('+') {
                hunk.new.push(new);
            }
        }
    }
    Ok(hunks)
}

/// A table with its part of each difference, which are all to the table as it is.
fn patched(name: &str, text: &str, diffs: &[&str]) -> Result<String, String> {
    let of_each = diffs.iter().map(|diff| hunks(name, diff));
    let of_each: Vec<_> = of_each.collect::<Result<_, _>>()?;
    let mut all: Vec<_> = of_each.into_iter().flatten().collect();
    // What only comes goes before a line that another one takes away.
    all.sort_by_key(|hunk| (hunk.before, !hunk.gone.is_empty()));
    let old: Vec<&str> = text.lines().collect();
    let (mut out, mut at) = (Vec::with_capacity(old.len()), 0);
    for Hunk { before, gone, new } in all {
        let end = before + gone.len();
        // Two that change the same line do not go together.
        if before < at || old.get(before..end) != Some(&gone[..]) {
            let line = before + 1;
            return Err(format!(
                "{name} is no longer what the difference is to: line {line}"
            ));
        }
        out.extend_from_slice(&old[at..before]);
        out.extend(new);
        at = end;
    }
    out.extend_from_slice(&old[at..]);
    Ok(out.into_iter().flat_map(|line| [line, "\n"]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(addons: &[&str]) -> Result<Arc<Registry>, String> {
        Ok(of(&addons.iter().map(|a| (*a).to_owned()).collect())?.registry())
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
        // A German database has another one, and can have both.
        let german = with(&[DIN5008]).unwrap();
        let all = with(&[PEPPOL[0], PEPPOL[1], DIN5008]).unwrap();
        let position = |r: &Registry| r.field("res.company", "has_position_column").is_some();
        assert_eq!(
            [&*without, &*both, &*german, &*all].map(position),
            [false, false, true, true]
        );
        assert_eq!((sent(&german), sent(&all)), (false, true));
        // What stood behind the difference still does.
        for registry in [&without, &both, &german, &all] {
            assert!(registry
                .field("validate.account.move", "move_ids")
                .is_some());
        }
        assert!(with(&PEPPOL[..1]).is_err());
    }

    #[test]
    fn a_vat_number_is_checked_where_its_addon_is() {
        let with = |addons: &[&str]| with(addons).unwrap();
        let of = |r: &Registry, name: &str| r.field("res.partner", name).cloned();
        let checks = |r: &Registry| of(r, "vat").unwrap().inverse == "_inverse_vat";
        let belgian = |r: &Registry| !of(r, "company_registry").unwrap().depends.is_empty();
        for peppol in [&PEPPOL[..], &[]] {
            let and = |more: &[&str]| with(&[peppol, more].concat());
            let all = [
                and(&[]),
                and(&["base_vat"]),
                and(&["base_vat", "l10n_be"]),
                and(&["base_vat", DIN5008]),
            ];
            let all = all.each_ref().map(|r| {
                assert_eq!(of(r, "vies_valid").is_some(), checks(r));
                (checks(r), belgian(r))
            });
            let wanted = [(false, false), (true, false), (true, true), (true, false)];
            assert_eq!(all, wanted);
        }
    }

    #[test]
    fn a_difference_to_another_table_is_an_error() {
        let diff = "--- t.tsv\n+++ t.tsv\n@@ -1,0 +2 @@\n+x\n@@ -3 +4 @@\n-c\n+d\n";
        let table = "a\nb\nc\ne\n";
        assert_eq!(patched("t.tsv", table, &[diff]).unwrap(), "a\nx\nb\nd\ne\n");
        assert_eq!(patched("u.tsv", "a\n", &[diff]).unwrap(), "a\n");
        assert!(patched("t.tsv", "a\nb\ne\nc\n", &[diff]).is_err());
        assert!(patched("t.tsv", "a\n", &[diff]).is_err());
        // Another one is to the same table, not to what the first makes of it.
        let other = "--- t.tsv\n+++ t.tsv\n@@ -2,0 +3 @@\n+y\n";
        for both in [[diff, other], [other, diff]] {
            assert_eq!(
                patched("t.tsv", table, &both).unwrap(),
                "a\nx\nb\ny\nd\ne\n"
            );
        }
        assert!(patched("t.tsv", table, &[diff, diff]).is_err());
    }
}
