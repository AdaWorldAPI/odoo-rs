//! What is refused although no compiled rule refuses it.
//!
//! `refused.tsv` has conditions on a company or a move. The others are addons
//! that change the rules that are compiled here: the compiler harvests every redefinition in Odoo's tree
//! (`harvest/lower/odoo.overrides.tsv`). One that was read and makes no
//! difference is in `reviewed.tsv`; an addon with any other is refused.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, PoisonError};

use od_orm::database::{Cell, Database};

use crate::{
    array, ActionError, Done, FULL, LINE, MOVE, PARTIAL, PARTNER, PAYMENT, PRODUCT, REGISTER,
    REVERSAL, STATEMENT, TRANSACTION,
};

const HARVEST: &str = include_str!("../../../harvest/lower/odoo.overrides.tsv");
/// The same for what only a document is made with.
const OF_DOCUMENTS: &str = include_str!("../../../harvest/lower/odoo.overrides.apart.tsv");
const REVIEWED: &str = include_str!("reviewed.tsv");
const REFUSED: &str = include_str!("refused.tsv");

/// The models whose records are written here. Of another model, a new check or
/// a rule for deleting it or a further column does not matter.
const WRITTEN: &[&str] = &[
    MOVE,
    LINE,
    PARTIAL,
    FULL,
    REVERSAL,
    PAYMENT,
    REGISTER,
    "account.analytic.line",
    TRANSACTION,
    STATEMENT,
];

/// What is done only while a contact is made or changed, by model and method. With the
/// checks and computed columns of a contact, whoever has a say in it has none in what is
/// done to moves and payments.
const OF_CONTACTS: &[(&str, &str)] = &[
    (PARTNER, "_check_vat"),
    (PARTNER, "_commercial_fields"),
    (PARTNER, "_get_peppol_verification_state"),
    (PARTNER, "_log_verification_state_update"),
    (PARTNER, "_onchange_country_id"),
    (PARTNER, "_onchange_vat"),
    (PARTNER, "_peppol_fill_participant_supported_documents"),
    (PARTNER, "button_account_peppol_check_partner_endpoint"),
    (
        "product.pricelist",
        "_get_partner_pricelist_multi_search_domain_hook",
    ),
];

/// The same, and how a country has its tax numbers.
fn is_of_contacts(model: &str, name: &str) -> bool {
    let of_country = ["check_vat_", "format_vat_"];
    let of_country = of_country.iter().any(|of| name.starts_with(of));
    OF_CONTACTS.contains(&(model, name)) || model == PARTNER && of_country
}

/// Models that no action here goes to: what the client opens, sending, and jobs. Only
/// a method that is asked for by name does (`ask`).
const NOT_REACHED: &[&str] = &[
    "account.invoice.report",
    "account.move.send",
    "account.move.send.batch.wizard",
    "account.move.send.wizard",
    "ir.actions.act_url",
    "ir.actions.act_window",
    "ir.actions.act_window.view",
    "ir.actions.act_window_close",
    "ir.actions.actions",
    "ir.actions.report",
    "ir.actions.server",
    "ir.cron",
    "ir.cron.progress",
    "ir.embedded.actions",
    "ir.ui.view",
];

fn rows<const N: usize>(table: &'static str) -> impl Iterator<Item = [&'static str; N]> {
    let rows = table.lines().filter(|l| !l.starts_with('#'));
    rows.filter_map(|l| l.split('\t').collect::<Vec<_>>().try_into().ok())
}

/// Whether a redefinition of this kind has a say in what is done here. A
/// `depends` goes with a method of its own, and an `onchange` with a form.
fn matters(model: &str, name: &str, kind: &str) -> bool {
    match kind {
        "method" if is_of_contacts(model, name) => false,
        "method" | "field" => !NOT_REACHED.contains(&model),
        "constrains" | "ondelete" | "computed" => WRITTEN.contains(&model),
        _ => false,
    }
}

/// What the `installed` addons change that nobody has reviewed, as
/// `addon: model.name`.
pub(crate) fn unreviewed(installed: &BTreeSet<String>) -> Vec<String> {
    among(HARVEST, installed, matters)
}

/// The same for a contact that is made or changed.
fn of_contacts(model: &str, name: &str, kind: &str) -> bool {
    match kind {
        "constrains" | "computed" => [PARTNER, "snailmail.letter"].contains(&model),
        // A form has these in place of Odoo's.
        "onchange" => model == PARTNER,
        "method" => is_of_contacts(model, name),
        _ => false,
    }
}

/// Refuse a contact where an addon has rules for it that nobody has reviewed.
pub(crate) fn contacts(installed: &BTreeSet<String>) -> Done<()> {
    told(&read(HARVEST, installed, of_contacts)).map_or(Ok(()), refused)
}

/// What is written with a product.
const OF_PRODUCTS: &[&str] = &[
    PRODUCT,
    "product.product",
    "product.template.attribute.line",
    "product.template.attribute.value",
    "product.pricelist.item",
    "product.combo.item",
];

/// Refuse a product where an addon has rules for it that nobody has reviewed. Any other
/// redefinition refuses the addon as a whole.
pub(crate) fn products(installed: &BTreeSet<String>) -> Done<()> {
    let own = |model: &str, _: &str, kind: &str| {
        ["constrains", "computed", "ondelete", "onchange"].contains(&kind)
            && OF_PRODUCTS.contains(&model)
    };
    told(&read(HARVEST, installed, own)).map_or(Ok(()), refused)
}

/// The same for a document of a move, which writes nothing.
fn of_documents(installed: &BTreeSet<String>) -> Vec<String> {
    among(OF_DOCUMENTS, installed, |model, _, kind| {
        model != PAYMENT && matches!(kind, "method" | "field")
    })
}

/// Why no receipt of a payment is made here besides, if there is a reason. What changes a
/// payment changes no document of a move.
pub(crate) fn receipts(installed: &BTreeSet<String>) -> Option<String> {
    told(&read(OF_DOCUMENTS, installed, |model, _, kind| {
        model == PAYMENT && matches!(kind, "method" | "field" | "computed")
    }))
}

/// What was said of a table, and of which addons.
type Said = (BTreeSet<String>, Vec<String>);

/// What was said last of each table. Every page asks for it, and the tables are what they
/// are for as long as the program is.
static SAID: Mutex<BTreeMap<usize, Said>> = Mutex::new(BTreeMap::new());

fn among(
    table: &'static str,
    installed: &BTreeSet<String>,
    matters: fn(&str, &str, &str) -> bool,
) -> Vec<String> {
    let mut all = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((of, said)) = all.get(&(table.as_ptr() as usize)) {
        if of == installed {
            return said.clone();
        }
    }
    let said = read(table, installed, matters);
    let last = (installed.clone(), said.clone());
    all.insert(table.as_ptr() as usize, last);
    said
}

fn read(
    table: &'static str,
    installed: &BTreeSet<String>,
    matters: fn(&str, &str, &str) -> bool,
) -> Vec<String> {
    let reviewed: BTreeSet<[&str; 3]> = rows(REVIEWED)
        .map(|[addon, model, name, _why]| [addon, model, name])
        .collect();
    rows(table)
        .filter(|[model, name, kind, addon, _place]| {
            installed.contains(*addon)
                && matters(model, name, kind)
                && !reviewed.contains(&[*addon, *model, *name])
        })
        .map(|[model, name, _, addon, _]| format!("{addon}: {model}.{name}"))
        .collect()
}

fn refused<T>(what: String) -> Done<T> {
    Err(ActionError::Unsupported(what))
}

/// The addons of a database.
pub(crate) fn installed(database: &dyn Database) -> Done<BTreeSet<String>> {
    let sql = "SELECT name::text FROM ir_module_module
                WHERE state IN ('installed', 'to upgrade', 'to remove') ORDER BY name";
    let installed = database.query(sql)?.rows;
    let installed = installed.iter().filter_map(|row| match row.first() {
        Some(Cell::Text(name)) => Some(name.clone()),
        _ => None,
    });
    Ok(installed.collect())
}

/// Refuse a database with an addon whose rules nobody has reviewed.
pub(crate) fn addons(installed: &BTreeSet<String>) -> Done<()> {
    told(&unreviewed(installed)).map_or(Ok(()), refused)
}

/// What is said of rules that nobody has reviewed, if there are any.
fn told(unreviewed: &[String]) -> Option<String> {
    let some = unreviewed[..unreviewed.len().min(3)].join(", ");
    let all = unreviewed.len();
    (all > 0).then(|| format!("{all} rules of other addons, as {some}"))
}

/// Whether a row of `refused.tsv` is for these addons. The rules of an addon that
/// is compiled here apply without it too.
fn applies(addon: &str, installed: &BTreeSet<String>) -> bool {
    match addon.strip_prefix('!') {
        Some(missing) => !installed.contains(missing),
        None => addon.is_empty() || installed.contains(addon),
    }
}

/// Why no document of this company is made here, if there is a reason.
pub(crate) fn documents(
    database: &dyn Database,
    installed: &BTreeSet<String>,
    company: i32,
) -> Done<Option<String>> {
    if let Some(why) = told(&of_documents(installed)) {
        return Ok(Some(why));
    }
    for [of, addon, what, condition] in rows(REFUSED) {
        if of != "document" || !applies(addon, installed) {
            continue;
        }
        let sql = format!("SELECT 1 FROM res_company c WHERE c.id = {company} AND ({condition})");
        if !database.query(&sql)?.rows.is_empty() {
            return Ok(Some(format!("a document {what}")));
        }
    }
    Ok(None)
}

/// Whether records of this model are moves, or each has one. The others have numbers of
/// their own, which say nothing of the move that has the same.
fn is_of_a_move(model: &str) -> bool {
    [MOVE, LINE, TRANSACTION, STATEMENT].contains(&model)
}

/// Refuse records that need a rule which is not here.
pub(crate) fn check(
    database: &dyn Database,
    installed: &BTreeSet<String>,
    company: i32,
    model: &str,
    ids: &[i32],
) -> Done<()> {
    let none = ids.is_empty();
    let ids = array(ids);
    for [of, addon, what, condition] in rows(REFUSED) {
        let of_these = match of {
            "company" => true,
            // What its moves need, neither a contact nor a product does.
            "books" => ![PARTNER, PRODUCT].contains(&model),
            "document" => false,
            _ if none => false,
            "payment" => model == PAYMENT,
            _ => is_of_a_move(model),
        };
        if !applies(addon, installed) || !of_these {
            continue;
        }
        let rows = match of {
            "company" | "books" => format!("res_company c WHERE c.id = {company}"),
            _ if matches!(model, LINE | TRANSACTION | STATEMENT) => {
                let (of, by) = match model {
                    LINE => ("account_move_line", "id"),
                    TRANSACTION => ("account_bank_statement_line", "id"),
                    _ => ("account_bank_statement_line", "statement_id"),
                };
                format!(
                    "account_move m JOIN account_journal j ON j.id = m.journal_id
                      WHERE m.id IN (SELECT move_id FROM {of} WHERE {by} = ANY({ids}))"
                )
            }
            "payment" => format!("account_payment p WHERE p.id = ANY({ids})"),
            _ => format!(
                "account_move m JOIN account_journal j ON j.id = m.journal_id
                  WHERE m.id = ANY({ids})"
            ),
        };
        let sql = format!("SELECT 1 FROM {rows} AND ({condition}) LIMIT 1");
        if !database.query(&sql)?.rows.is_empty() {
            return refused(format!("a move {what}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(addons: &[&str]) -> Vec<String> {
        unreviewed(&addons.iter().map(ToString::to_string).collect())
    }

    #[test]
    fn an_addon_is_refused_for_what_nobody_reviewed() {
        assert_eq!(of(&["account", "mail", "l10n_be", "base_vat"]), [""; 0]);
        // Hours of work are invoiced by an addon that has its own reversal.
        let timesheets = of(&["sale_timesheet"]);
        let own = "sale_timesheet: account.move.reversal.reverse_moves";
        assert!(timesheets.iter().any(|w| w == own), "{timesheets:?}");
        // A check of journals that are not written here.
        assert!(rows::<5>(HARVEST).any(|[model, _, kind, addon, _]| {
            (model, kind, addon) == ("account.journal", "constrains", "point_of_sale")
        }));
        assert_eq!(of(&["account_peppol"]), [""; 0]);
        // A rule for contacts refuses contacts, and not the moves beside them.
        let installed = |addon: &str| BTreeSet::from(["account".to_owned(), addon.to_owned()]);
        assert!(contacts(&installed("l10n_it_edi")).is_err());
        assert!(contacts(&installed("l10n_ro")).is_err());
        let own = "l10n_ro: res.partner._commercial_fields".to_owned();
        assert!(!of(&["l10n_ro"]).contains(&own));
        for addon in [
            "account",
            "base_vat",
            "l10n_be",
            "l10n_de",
            "account_peppol",
        ] {
            assert!(contacts(&installed(addon)).is_ok(), "{addon}");
        }
    }

    /// An addon that gives the receipt another title has no say in an invoice.
    #[test]
    fn what_changes_a_receipt_changes_no_invoice() {
        let installed = |addon: &str| BTreeSet::from([addon.to_owned()]);
        let title = installed("l10n_nz");
        assert!(receipts(&title).is_some_and(|why| why.contains("_compute_payment_receipt_title")));
        assert_eq!(of_documents(&title), [""; 0]);
        assert_eq!(receipts(&installed("account_peppol")), None);
    }

    /// A contact can have the number of a move that is refused.
    #[test]
    fn a_contact_is_no_move() {
        assert!(rows::<4>(REFUSED).any(|[of, ..]| of == "move"));
        for model in [MOVE, LINE, TRANSACTION, STATEMENT] {
            assert!(is_of_a_move(model), "{model}");
        }
        for model in [PAYMENT, PARTNER, crate::PRODUCT] {
            assert!(!is_of_a_move(model), "{model}");
        }
    }

    /// A row of either table that is not read would hide something.
    #[test]
    fn every_row_is_read() {
        let lines = |table: &str| table.lines().filter(|l| !l.starts_with('#')).count();
        assert_eq!(rows::<5>(HARVEST).count(), lines(HARVEST));
        assert_eq!(rows::<4>(REVIEWED).count(), lines(REVIEWED));
        assert_eq!(rows::<4>(REFUSED).count(), lines(REFUSED));
        assert!(rows::<4>(REFUSED)
            .all(|[of, ..]| matches!(of, "books" | "company" | "document" | "move" | "payment")));
        // What Odoo no longer redefines needs no review.
        for [addon, model, name, _] in rows::<4>(REVIEWED) {
            let mut all = rows::<5>(HARVEST).chain(rows::<5>(OF_DOCUMENTS));
            let known = all.any(|r| [r[3], r[0], r[1]] == [addon, model, name]);
            assert!(known, "{addon}: {model}.{name}");
        }
    }
}
