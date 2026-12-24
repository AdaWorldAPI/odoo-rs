//! The posting host on Odoo's own `PostgreSQL` schema.

use crate::integrity::{float_repr, Chain, Record};
use crate::sequence::{
    anti_regex, deduce_reset, has_only_ascii_digits, is_supported, last_day_of_month, period,
    split, starting_name, FiscalYearEnd, Format, Reset, Start,
};
use chrono::{Datelike, Days, NaiveDate};
use postgres::error::SqlState;
use postgres::{Client, Row, Transaction};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Installed addons that change `_post` or the numbering in a way this host
/// does not implement (every `_post`, `_get_starting_sequence`,
/// `_get_last_sequence_domain` and `_deduce_sequence_number_reset` override in
/// the Odoo tree, less `l10n_de`, which is implemented, and
/// [`ADDON_CONDITIONS`]).
const OVERRIDING_ADDONS: &[&str] = &[
    "account_edi",
    "account_fleet",
    "l10n_ar",
    "l10n_br",
    "l10n_cl",
    "l10n_dk_nemhandel_response",
    "l10n_ec",
    "l10n_fr_pdp",
    "l10n_fr_pdp_penalty_rate",
    "l10n_hr_edi",
    "l10n_hu",
    "l10n_in",
    "l10n_in_edi",
    "l10n_it_edi",
    "l10n_it_edi_doi",
    "l10n_jo_edi",
    "l10n_latam_invoice_document",
    "l10n_lk_invoice",
    "l10n_my_edi",
    "l10n_my_edi_pos",
    "l10n_sa",
    "l10n_tr_gib_invoice_scenarios",
    "l10n_tr_nilvera_einvoice",
    "l10n_uy",
    "l10n_vn_edi_viettel",
    "product_email_template",
    "purchase_stock",
    "stock_account",
];

/// Installed addons whose override only matters to some moves: the addon, what
/// it does, and the moves it does it to.
const ADDON_CONDITIONS: &[(&str, &str, &str)] = &[
    (
        "account_debit_note",
        "a journal that numbers its debit notes apart",
        "COALESCE(j.debit_sequence, FALSE)",
    ),
    (
        "account_payment_interco",
        "clearing an invoice between companies",
        "EXISTS (SELECT 1 FROM account_invoice_transaction_rel r WHERE r.invoice_id = m.id)",
    ),
    (
        "account_peppol_response",
        "answering a bill received over Peppol",
        "m.move_type LIKE 'in_%' AND m.peppol_message_uuid IS NOT NULL",
    ),
    (
        "sale",
        "an invoice of a sales order or with online payments",
        "EXISTS (SELECT 1 FROM account_invoice_transaction_rel r WHERE r.invoice_id = m.id)
         OR EXISTS (SELECT 1 FROM sale_order_line_invoice_rel r
                      JOIN account_move_line l ON l.id = r.invoice_line_id WHERE l.move_id = m.id)",
    ),
];

/// Who posts, and when.
#[derive(Debug, Clone, Copy)]
pub struct Context {
    /// The current date in the user's time zone.
    pub today: NaiveDate,
    /// `res.users` id, written to `write_uid`.
    pub uid: i32,
    /// The user may review entries (`_is_user_able_to_review`); otherwise only
    /// moves of general journals are posted as checked.
    pub can_review: bool,
}

/// A rule of Odoo that a draft breaks.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Guard {
    /// The move is posted or cancelled already.
    NotDraft {
        /// The move's name.
        name: String,
        /// The move's id.
        id: i32,
    },
    /// The move has no accounting line.
    Empty,
    /// Debit and credit differ.
    Unbalanced,
    /// The journal is archived.
    ArchivedJournal(String),
    /// A line uses an archived account.
    ArchivedAccount,
    /// A line is distributed to an archived analytic account.
    ArchivedAnalyticAccount,
    /// The recipient's bank account is archived.
    ArchivedBankAccount,
    /// A line uses an account of another company.
    ForeignAccount,
    /// The document currency is inactive.
    InactiveCurrency(String),
    /// The invoice total is negative.
    NegativeTotal,
    /// A customer document has no partner.
    NoCustomer,
    /// A vendor document has no partner.
    NoVendor,
    /// A vendor document has no invoice date.
    NoBillDate,
    /// The move waits for this day to be posted by itself.
    Later(NaiveDate),
    /// The move's own name does not fit its date.
    NameDateMismatch(String),
    /// The accounting date is in a locked period, also after the shift.
    Locked,
    /// The numbering of a hashed journal has a gap, or a later number is
    /// hashed already.
    ChainGap,
}

/// Why nothing was posted.
#[derive(Debug)]
#[non_exhaustive]
pub enum PostError {
    /// Odoo would refuse these drafts too.
    Refused(BTreeSet<Guard>),
    /// Odoo would do something here that this host does not implement.
    Unsupported(String),
    /// The database failed.
    Db(postgres::Error),
}

impl From<postgres::Error> for PostError {
    fn from(e: postgres::Error) -> Self {
        Self::Db(e)
    }
}

impl fmt::Display for PostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(guards) => write!(f, "refused: {guards:?}"),
            Self::Unsupported(what) => write!(f, "not implemented: {what}"),
            Self::Db(e) => write!(f, "database: {e}"),
        }
    }
}

impl std::error::Error for PostError {}

/// A posted move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posted {
    /// `account.move` id.
    pub id: i32,
    /// The assigned name.
    pub name: String,
    /// The integrity hash, in a journal that secures its entries.
    pub inalterable_hash: Option<String>,
}

type Result<T> = std::result::Result<T, PostError>;

/// Posts drafts as `action_post` does on the same recordset: all of them, or
/// none, in one transaction of its own.
///
/// # Errors
///
/// See [`PostError`]. No error leaves a change in the database.
pub fn post(client: &mut Client, ctx: &Context, ids: &[i32]) -> Result<Vec<Posted>> {
    let mut tx = client.transaction()?;
    let posted = post_in(&mut tx, ctx, ids, None)?;
    tx.commit()?;
    Ok(posted)
}

/// What posting changes in drafts before it numbers them, by rules this crate
/// does not have.
pub trait Drafts {
    /// Give an invoice another accounting date, and its lines what follows
    /// from it. `false`: these rules do not cover this draft, and nothing was
    /// changed.
    ///
    /// # Errors
    ///
    /// See [`PostError`].
    fn set_date(&mut self, tx: &mut Transaction<'_>, id: i32, date: NaiveDate) -> Result<bool>;

    /// Date a customer document without an invoice date, and compute what
    /// follows from it. `false` as in [`Drafts::set_date`].
    ///
    /// # Errors
    ///
    /// See [`PostError`].
    fn date_invoice(&mut self, tx: &mut Transaction<'_>, id: i32, date: NaiveDate) -> Result<bool>;

    /// Compute the totals of these drafts again and create their analytic
    /// lines, in the order given.
    ///
    /// # Errors
    ///
    /// See [`PostError`].
    fn book(&mut self, tx: &mut Transaction<'_>, ids: &[i32]) -> Result<()>;

    /// Reconcile these moves, posted just now, with the posted moves they
    /// reverse.
    ///
    /// # Errors
    ///
    /// See [`PostError`].
    fn reverse(&mut self, tx: &mut Transaction<'_>, ids: &[i32]) -> Result<()>;
}

/// [`post`] in a transaction of the caller, who must roll it back after an
/// error. Without `drafts`, a draft with an analytic distribution is
/// [`PostError::Unsupported`].
///
/// # Errors
///
/// See [`PostError`].
pub fn post_within(
    tx: &mut Transaction<'_>,
    ctx: &Context,
    ids: &[i32],
    drafts: &mut dyn Drafts,
) -> Result<Vec<Posted>> {
    post_in(tx, ctx, ids, Some(drafts))
}

struct Move {
    id: i32,
    name: Option<String>,
    state: String,
    kind: String,
    date: NaiveDate,
    invoice_date: Option<NaiveDate>,
    reference: Option<String>,
    payment_reference: Option<String>,
    posted_before: bool,
    /// Whether it is to be posted by itself, on its date or again and again.
    auto_post: String,
    is_payment: bool,
    partner: Option<i32>,
    company_path: Vec<i32>,
    journal: Journal,
    fiscal: FiscalYearEnd,
    country_de: bool,
    lines: Vec<Line>,
}

struct Journal {
    id: i32,
    code: String,
    kind: String,
    refund_sequence: bool,
    payment_sequence: bool,
    hashed: bool,
    reference_model: String,
    reference_type: String,
}

struct Line {
    id: i32,
    display_type: String,
    account: Option<i32>,
    account_type: Option<String>,
    partner: Option<i32>,
    debit: f64,
    credit: f64,
    digits: usize,
    maturity: Option<NaiveDate>,
}

impl Move {
    fn is_sale(&self) -> bool {
        matches!(self.kind.as_str(), "out_invoice" | "out_refund")
    }
    fn is_purchase(&self) -> bool {
        matches!(self.kind.as_str(), "in_invoice" | "in_refund")
    }
    fn is_refund(&self) -> bool {
        matches!(self.kind.as_str(), "out_refund" | "in_refund")
    }
    fn is_invoice(&self) -> bool {
        self.kind != "entry"
    }
    fn is_receipt(&self) -> bool {
        matches!(self.kind.as_str(), "out_receipt" | "in_receipt")
    }
}

fn named(name: Option<&str>) -> Option<&str> {
    name.filter(|n| !n.is_empty() && *n != "/")
}

fn post_in(
    tx: &mut Transaction<'_>,
    ctx: &Context,
    ids: &[i32],
    mut drafts: Option<&mut dyn Drafts>,
) -> Result<Vec<Posted>> {
    refuse_overriding_addons(tx)?;
    // The journal row serializes posters: the next one reads the last number
    // and the last hash only after this transaction has ended. Odoo takes no
    // such lock; against an Odoo server the unique index on (name, journal)
    // decides, see `assign_name`.
    tx.execute(
        "SELECT id FROM account_journal
          WHERE id IN (SELECT journal_id FROM account_move WHERE id = ANY($1))
          ORDER BY id FOR NO KEY UPDATE",
        &[&ids],
    )?;
    tx.execute(
        "SELECT id FROM account_move WHERE id = ANY($1) ORDER BY id FOR UPDATE",
        &[&ids],
    )?;
    let mut moves = load(tx, ids)?;
    if let Some(drafts) = &mut drafts {
        if date_undated(tx, ctx, &moves, &mut **drafts)? {
            moves = load(tx, ids)?;
        }
    }
    check(tx, ctx, &moves, drafts.is_some())?;
    for m in &moves {
        readable(m.name.as_deref())?;
    }
    // Not `as_deref_mut`, which would ask for drafts that live as long.
    match &mut drafts {
        Some(drafts) => shift_out_of_locked_periods(tx, ctx, &mut moves, Some(&mut **drafts))?,
        None => shift_out_of_locked_periods(tx, ctx, &mut moves, None)?,
    }
    let unchecked_until = unchecked_until(tx)?;
    let fits = |m: &Move, name: &str| {
        // Also for a number given here: a journal may continue a name whose
        // years are not this company's fiscal year.
        if m.date > unchecked_until && !Format::parse(name).matches_date(m.date, m.fiscal) {
            return Err(PostError::Refused(
                [Guard::NameDateMismatch(name.into())].into(),
            ));
        }
        Ok(())
    };
    // Before anything takes an id.
    for m in &moves {
        if let Some(name) = named(m.name.as_deref()) {
            fits(m, name)?;
        }
    }
    let reversing = reversing(tx, ids)?;
    if let Some(drafts) = &mut drafts {
        drafts.book(tx, ids)?;
    }

    set_posted(tx, ctx, &moves)?;
    // Numbers are given in this order, whatever the order of the ids.
    let mut order: Vec<usize> = (0..moves.len()).collect();
    order.sort_by_key(|&i| {
        let m = &moves[i];
        (m.date, m.reference.clone().unwrap_or_default(), m.id)
    });
    for i in order {
        let own_name = named(moves[i].name.as_deref()).is_some();
        let name = if own_name {
            moves[i].name.clone().unwrap_or_default()
        } else {
            assign_name(tx, &moves[i])?
        };
        fits(&moves[i], &name)?;
        let (prefix, number) = split(&name);
        tx.execute(
            "UPDATE account_move SET sequence_prefix = $2, sequence_number = $3 WHERE id = $1",
            &[&moves[i].id, &prefix, &number],
        )?;
        moves[i].name = Some(name);
        update_gap_flags(tx, &moves[i], !own_name)?;
        write_reference(tx, &mut moves[i])?;
    }
    name_lines(tx, ctx, &moves)?;
    allow_private_shares(tx, ctx, ids)?;
    let matched = entries_of(tx, ids)?;
    if let Some(drafts) = drafts.filter(|_| !reversing.is_empty()) {
        drafts.reverse(tx, &reversing)?;
    }
    // The exchange difference entries of what they are reconciled with count
    // once more.
    moves.extend(load(tx, &matched)?);
    raise_partner_ranks(tx, &moves)?;
    moves.truncate(ids.len());
    hash_chains(tx, &moves)?;

    let rows = tx.query(
        "SELECT id, name, inalterable_hash FROM account_move WHERE id = ANY($1)
          ORDER BY array_position($1, id)",
        &[&ids],
    )?;
    Ok(rows
        .iter()
        .map(|r| Posted {
            id: r.get(0),
            name: r.get(1),
            inalterable_hash: r.get(2),
        })
        .collect())
}

/// The items of posted moves have their name and state.
fn name_lines(tx: &mut Transaction<'_>, ctx: &Context, moves: &[Move]) -> Result<()> {
    for m in moves {
        tx.execute(
            "UPDATE account_move_line SET parent_state = 'posted', move_name = $2,
                        write_uid = $3, write_date = now() AT TIME ZONE 'UTC' WHERE move_id = $1",
            &[&m.id, &m.name, &ctx.uid],
        )?;
        tx.execute(
            "UPDATE account_move_line SET name = $2 || CASE display_type
                      WHEN 'non_deductible_tax' THEN ' - private part (taxes)' ELSE ' - private part' END
              WHERE move_id = $1 AND display_type IN ('non_deductible_tax', 'non_deductible_product_total')",
            &[&m.id, &m.name],
        )?;
    }
    Ok(())
}

/// Date the customer documents that have no invoice date. Whether any was.
fn date_undated(
    tx: &mut Transaction<'_>,
    ctx: &Context,
    moves: &[Move],
    drafts: &mut dyn Drafts,
) -> Result<bool> {
    let mut any = false;
    for m in moves {
        if m.state == "draft" && m.kind.starts_with("out_") && m.invoice_date.is_none() {
            any |= drafts.date_invoice(tx, m.id, ctx.today)?;
        }
    }
    Ok(any)
}

fn set_posted(tx: &mut Transaction<'_>, ctx: &Context, moves: &[Move]) -> Result<()> {
    let now = "now() AT TIME ZONE 'UTC'";
    for m in moves {
        let checked = m.journal.kind == "general" || ctx.can_review;
        tx.execute(
            &format!(
                "UPDATE account_move SET state = 'posted', posted_before = TRUE, checked = $2,
                        write_uid = $3, write_date = {now} WHERE id = $1"
            ),
            &[&m.id, &checked, &ctx.uid],
        )?;
        if m.is_invoice() {
            settle_zero(tx, m.id)?;
        }
        if m.country_de && m.is_sale() {
            // l10n_de: the delivery date is mandatory on German invoices. It is
            // a write of its own there, which marks the move as edited.
            tx.execute(
                "UPDATE account_move
                    SET delivery_date = COALESCE(invoice_date, $2), is_manually_modified = TRUE
                  WHERE id = $1 AND delivery_date IS NULL",
                &[&m.id, &ctx.today],
            )?;
        }
    }
    Ok(())
}

/// What has nothing left to pay is paid when it is posted. A draft whose
/// residual was never stored still owes its total.
fn settle_zero(tx: &mut Transaction<'_>, move_id: i32) -> Result<()> {
    tx.execute(
        "UPDATE account_move m SET payment_state = 'paid' FROM res_currency c
          WHERE m.id = $1 AND c.id = m.currency_id
            AND ROUND(COALESCE(m.amount_residual, m.amount_total, 0), c.decimal_places) = 0
            AND COALESCE(m.payment_state, '') NOT IN ('invoicing_legacy', 'blocked')",
        &[&move_id],
    )?;
    Ok(())
}

/// Who posts a bill with a private share sees such shares from then on.
fn allow_private_shares(tx: &mut Transaction<'_>, ctx: &Context, ids: &[i32]) -> Result<()> {
    tx.execute(
        "INSERT INTO res_groups_users_rel (gid, uid)
         SELECT d.res_id, $1 FROM ir_model_data d
          WHERE d.module = 'account' AND d.name = 'group_partial_purchase_deductibility'
            AND EXISTS (SELECT 1 FROM account_move m JOIN account_move_line l ON l.move_id = m.id
                         WHERE m.id = ANY($2) AND m.move_type = 'in_invoice'
                           AND l.display_type IN ('product', 'line_section', 'line_subsection', 'line_note')
                           AND COALESCE(l.deductible_amount, 0) <> 100)
         ON CONFLICT DO NOTHING",
        &[&ctx.uid, &ids],
    )?;
    Ok(())
}

/// The date up to which names need not fit their dates
/// (`sequence.mixin.constraint_start_date`).
///
/// # Errors
///
/// [`PostError::Db`].
pub fn unchecked_until(tx: &mut Transaction<'_>) -> Result<NaiveDate> {
    let row = tx.query_opt(
        "SELECT value FROM ir_config_parameter
          WHERE key = 'sequence.mixin.constraint_start_date'",
        &[],
    )?;
    Ok(row
        .and_then(|r| r.get::<_, Option<String>>(0))
        .and_then(|v| v.parse().ok())
        .unwrap_or_default())
}

fn installed(tx: &mut Transaction<'_>, addons: &[&str]) -> Result<Vec<String>> {
    Ok(tx
        .query(
            "SELECT name FROM ir_module_module
              WHERE name = ANY($1) AND state IN ('installed', 'to upgrade', 'to remove')
              ORDER BY name",
            &[&addons],
        )?
        .iter()
        .map(|r| r.get(0))
        .collect())
}

fn refuse_overriding_addons(tx: &mut Transaction<'_>) -> Result<()> {
    let found = installed(tx, OVERRIDING_ADDONS)?;
    if found.is_empty() {
        Ok(())
    } else {
        Err(PostError::Unsupported(format!(
            "posting with these addons installed: {}",
            found.join(", ")
        )))
    }
}

const MOVE_SQL: &str = "
SELECT m.id, m.name, m.state, m.move_type, m.date, m.invoice_date, m.ref, m.payment_reference,
       COALESCE(m.posted_before, FALSE) AS posted_before,
       COALESCE(m.auto_post, 'no') AS auto_post,
       m.origin_payment_id IS NOT NULL AS is_payment,
       m.partner_id,
       string_to_array(trim(both '/' from c.parent_path), '/')::int4[] AS company_path,
       j.id AS journal_id, j.code, j.type AS journal_type,
       COALESCE(j.refund_sequence, FALSE) AS refund_sequence,
       COALESCE(j.payment_sequence, FALSE) AS payment_sequence,
       COALESCE(j.restrict_mode_hash_table, FALSE) AS hashed,
       COALESCE(j.invoice_reference_model, '') AS reference_model,
       COALESCE(j.invoice_reference_type, '') AS reference_type,
       c.fiscalyear_last_month::int4 AS fy_month, c.fiscalyear_last_day AS fy_day,
       COALESCE(country.code = 'DE', FALSE)
         AND EXISTS (SELECT 1 FROM ir_module_module
                      WHERE name = 'l10n_de' AND state = 'installed') AS country_de
  FROM account_move m
  JOIN account_journal j ON j.id = m.journal_id
  JOIN res_company c ON c.id = m.company_id
  LEFT JOIN res_country country ON country.id = c.account_fiscal_country_id
 WHERE m.id = ANY($1)
 ORDER BY array_position($1, m.id)";

fn load(tx: &mut Transaction<'_>, ids: &[i32]) -> Result<Vec<Move>> {
    let rows = tx.query(MOVE_SQL, &[&ids])?;
    if rows.len() != ids.len() {
        return Err(PostError::Unsupported(
            "a move id is missing or listed twice".to_string(),
        ));
    }
    let mut moves = Vec::with_capacity(rows.len());
    for r in &rows {
        let id: i32 = r.get("id");
        moves.push(read_move(r, load_lines(tx, id)?));
    }
    Ok(moves)
}

fn read_move(r: &Row, lines: Vec<Line>) -> Move {
    let unsigned = |column: &str| u32::try_from(r.get::<_, i32>(column)).unwrap_or(1);
    Move {
        id: r.get("id"),
        name: r.get("name"),
        state: r.get("state"),
        kind: r.get("move_type"),
        date: r.get("date"),
        invoice_date: r.get("invoice_date"),
        reference: r.get("ref"),
        payment_reference: r.get("payment_reference"),
        posted_before: r.get("posted_before"),
        auto_post: r.get("auto_post"),
        is_payment: r.get("is_payment"),
        partner: r.get("partner_id"),
        company_path: r.get("company_path"),
        journal: Journal {
            id: r.get("journal_id"),
            code: r.get("code"),
            kind: r.get("journal_type"),
            refund_sequence: r.get("refund_sequence"),
            payment_sequence: r.get("payment_sequence"),
            hashed: r.get("hashed"),
            reference_model: r.get("reference_model"),
            reference_type: r.get("reference_type"),
        },
        fiscal: FiscalYearEnd {
            month: unsigned("fy_month"),
            day: unsigned("fy_day"),
        },
        country_de: r.get("country_de"),
        lines,
    }
}

fn load_lines(tx: &mut Transaction<'_>, move_id: i32) -> Result<Vec<Line>> {
    let rows = tx.query(
        "SELECT l.id, COALESCE(l.display_type, 'product') AS display_type, l.account_id,
                a.account_type, l.partner_id,
                COALESCE(l.debit, 0)::float8 AS debit, COALESCE(l.credit, 0)::float8 AS credit,
                cur.decimal_places, l.date_maturity
           FROM account_move_line l
           JOIN res_currency cur ON cur.id = l.currency_id
           LEFT JOIN account_account a ON a.id = l.account_id
          WHERE l.move_id = $1 ORDER BY l.id",
        &[&move_id],
    )?;
    Ok(rows
        .iter()
        .map(|r| Line {
            id: r.get(0),
            display_type: r.get(1),
            account: r.get(2),
            account_type: r.get(3),
            partner: r.get(4),
            debit: r.get(5),
            credit: r.get(6),
            digits: usize::try_from(r.get::<_, i32>(7)).unwrap_or(0),
            maturity: r.get(8),
        })
        .collect())
}

const ANALYTIC: &str = "analytic lines";
const RECONCILED: &str = "a draft that is reconciled already";
const REVERSAL: &str = "reconciling a draft reversal with its posted original";

/// Money comes in, to a bank account of the company that nobody has trusted.
const UNTRUSTED: &str = "m.move_type IN ('out_invoice', 'in_refund', 'out_receipt')
    AND EXISTS (SELECT 1 FROM res_partner_bank b
                 WHERE b.id = m.partner_bank_id AND NOT COALESCE(b.allow_out_payment, FALSE))";

/// Odoo's own user, for whom nothing is asked.
const SUPERUSER: i32 = 1;

/// Conditions under which Odoo's `_post` does more than this host.
const UNSUPPORTED: &[(&str, &str)] = &[
    ("a recurring move", "m.auto_post NOT IN ('no', 'at_date')"),
    (
        REVERSAL,
        "EXISTS (SELECT 1 FROM account_move o WHERE o.id = m.reversed_entry_id AND o.state = 'posted')",
    ),
    ("a self-billing journal", "COALESCE(j.is_self_billing, FALSE)"),
    (
        "a journal with its own sequence regex",
        "COALESCE(j.sequence_override_regex, '') <> ''",
    ),
    (
        ANALYTIC,
        "EXISTS (SELECT 1 FROM account_move_line l WHERE l.move_id = m.id
                    AND COALESCE(l.analytic_distribution, '{}'::jsonb) NOT IN ('{}'::jsonb, 'false'::jsonb, 'null'::jsonb))",
    ),
    (
        RECONCILED,
        "EXISTS (SELECT 1 FROM account_move_line l JOIN account_partial_reconcile p
                     ON l.id IN (p.debit_move_id, p.credit_move_id) WHERE l.move_id = m.id
                    AND (m.move_type <> 'entry' OR p.exchange_move_id IS NOT NULL OR p.draft_caba_move_vals IS NOT NULL))",
    ),
    (
        "a reconciled draft with a tax that is due on payment",
        "EXISTS (SELECT 1 FROM account_move_line l JOIN account_partial_reconcile p
                     ON l.id IN (p.debit_move_id, p.credit_move_id)
                   JOIN account_move_line o ON o.id IN (p.debit_move_id, p.credit_move_id)
                   JOIN account_move_line t ON t.move_id = o.move_id
              LEFT JOIN account_move_line_account_tax_rel r ON r.account_move_line_id = t.id
              LEFT JOIN account_tax x ON x.id IN (r.account_tax_id, t.tax_line_id)
                  WHERE l.move_id = m.id AND (p.draft_caba_move_vals IS NOT NULL OR x.tax_exigibility = 'on_payment'))",
    ),
    (
        "reconciling lines marked for it by an import",
        "EXISTS (SELECT 1 FROM account_move_line l WHERE l.move_id = m.id AND l.matching_number LIKE 'I%')",
    ),
    (
        "a customer document without an invoice date",
        "m.move_type LIKE 'out_%' AND m.invoice_date IS NULL",
    ),
    (
        "lines whose partner is not the invoice's",
        "m.move_type IN ('out_invoice', 'out_refund', 'in_invoice', 'in_refund')
          AND EXISTS (SELECT 1 FROM account_move_line l WHERE l.move_id = m.id
                         AND l.display_type NOT IN ('line_section', 'line_subsection', 'line_note')
                         AND l.partner_id IS DISTINCT FROM m.commercial_partner_id)",
    ),
    (
        "a quick-edit total",
        "COALESCE(m.quick_edit_total_amount, 0) <> 0 AND c.quick_edit_mode IS NOT NULL",
    ),
    ("a bank statement line", "m.statement_line_id IS NOT NULL"),
];

fn check(tx: &mut Transaction<'_>, ctx: &Context, moves: &[Move], with_drafts: bool) -> Result<()> {
    let ids: Vec<i32> = moves.iter().map(|m| m.id).collect();
    let mut broken = BTreeSet::new();
    for m in moves {
        if m.state != "draft" {
            broken.insert(Guard::NotDraft {
                name: m.name.clone().unwrap_or_default(),
                id: m.id,
            });
        }
        if !m.lines.iter().any(|l| !l.display_type.starts_with("line_")) {
            broken.insert(Guard::Empty);
        }
        if m.partner.is_none() {
            if m.is_sale() {
                broken.insert(Guard::NoCustomer);
            } else if m.is_purchase() {
                broken.insert(Guard::NoVendor);
            }
        }
        if (m.is_purchase() || m.kind == "in_receipt") && m.invoice_date.is_none() {
            broken.insert(Guard::NoBillDate);
        }
        if m.auto_post != "no" && m.date > ctx.today {
            broken.insert(Guard::Later(m.date));
        }
    }
    let rows = tx.query(
        "SELECT NOT COALESCE(j.active, FALSE), COALESCE(j.name->>'en_US', j.code),
                NOT cur.active, cur.name, m.move_type <> 'entry' AND m.amount_total < 0,
                (SELECT ROUND(SUM(l.balance), cc.decimal_places) FROM account_move_line l
                  WHERE l.move_id = m.id) <> 0,
                EXISTS (SELECT 1 FROM account_move_line l JOIN account_account a
                          ON a.id = l.account_id WHERE l.move_id = m.id AND NOT a.active),
                EXISTS (SELECT 1 FROM account_move_line l WHERE l.move_id = m.id
                           AND l.account_id IS NOT NULL AND NOT EXISTS (
                             SELECT 1 FROM account_account_res_company_rel rel
                              WHERE rel.account_account_id = l.account_id
                                AND rel.res_company_id = ANY(
                                  string_to_array(trim(both '/' from c.parent_path), '/')::int4[]))),
                EXISTS (SELECT 1 FROM account_move_line l,
                               jsonb_object_keys(CASE jsonb_typeof(l.analytic_distribution)
                                 WHEN 'object' THEN l.analytic_distribution ELSE '{}' END) AS k(ids)
                          JOIN account_analytic_account a
                            ON a.id = ANY(string_to_array(k.ids, ',')::int[])
                         WHERE l.move_id = m.id AND NOT COALESCE(a.active, FALSE)),
                m.move_type <> 'entry' AND EXISTS (SELECT 1 FROM res_partner_bank b
                         WHERE b.id = m.partner_bank_id AND NOT COALESCE(b.active, FALSE))
           FROM account_move m
           JOIN account_journal j ON j.id = m.journal_id
           JOIN res_company c ON c.id = m.company_id
           JOIN res_currency cc ON cc.id = c.currency_id
           JOIN res_currency cur ON cur.id = m.currency_id
          WHERE m.id = ANY($1)",
        &[&ids],
    )?;
    for r in rows {
        let is = |i: usize| r.get::<_, Option<bool>>(i).unwrap_or(false);
        if is(0) {
            broken.insert(Guard::ArchivedJournal(r.get(1)));
        }
        if is(2) {
            broken.insert(Guard::InactiveCurrency(r.get(3)));
        }
        for (i, guard) in [
            (4, Guard::NegativeTotal),
            (5, Guard::Unbalanced),
            (6, Guard::ArchivedAccount),
            (7, Guard::ForeignAccount),
            (8, Guard::ArchivedAnalyticAccount),
            (9, Guard::ArchivedBankAccount),
        ] {
            if is(i) {
                broken.insert(guard);
            }
        }
    }
    if !broken.is_empty() {
        return Err(PostError::Refused(broken));
    }
    refuse_unsupported(tx, ctx, &ids, with_drafts)
}

/// Refuse what Odoo does more for than this host, and leave out the bank
/// accounts that it leaves out.
fn refuse_unsupported(
    tx: &mut Transaction<'_>,
    ctx: &Context,
    ids: &[i32],
    with_drafts: bool,
) -> Result<()> {
    let mut conditions = UNSUPPORTED.to_vec();
    if with_drafts {
        conditions.retain(|(what, _)| ![ANALYTIC, REVERSAL, RECONCILED].contains(what));
    }
    if ctx.uid != SUPERUSER {
        conditions.push(("asking to trust the bank account of the company", UNTRUSTED));
    }
    for (addon, what, condition) in ADDON_CONDITIONS {
        if !installed(tx, &[addon])?.is_empty() {
            conditions.push((what, condition));
        }
    }
    for (what, condition) in conditions {
        let hit = tx.query_opt(
            &format!(
                "SELECT m.id FROM account_move m
                   JOIN account_journal j ON j.id = m.journal_id
                   JOIN res_company c ON c.id = m.company_id
                  WHERE m.id = ANY($1) AND ({condition}) ORDER BY m.id LIMIT 1"
            ),
            &[&ids],
        )?;
        if let Some(row) = hit {
            let id: i32 = row.get(0);
            return Err(PostError::Unsupported(format!("{what} (move {id})")));
        }
    }
    // Odoo does not stop an automated flow for it, it leaves the account out.
    tx.execute(
        &format!(
            "UPDATE account_move m SET partner_bank_id = NULL WHERE m.id = ANY($1) AND {UNTRUSTED}"
        ),
        &[&ids],
    )?;
    Ok(())
}

/// The latest lock date that `date` violates, of those that apply.
fn violated_lock(
    tx: &mut Transaction<'_>,
    m: &Move,
    date: NaiveDate,
    with_tax: bool,
) -> Result<Option<NaiveDate>> {
    let row = tx.query_one(
        "SELECT GREATEST(MAX(fiscalyear_lock_date), MAX(hard_lock_date)),
                MAX(sale_lock_date), MAX(purchase_lock_date), MAX(tax_lock_date)
           FROM res_company WHERE id = ANY($1)",
        &[&m.company_path],
    )?;
    let applies = [
        true,
        m.journal.kind == "sale",
        m.journal.kind == "purchase",
        with_tax,
    ];
    Ok(applies
        .iter()
        .enumerate()
        .filter(|(_, applies)| **applies)
        .filter_map(|(i, _)| row.get::<_, Option<NaiveDate>>(i))
        .filter(|lock| date <= *lock)
        .max())
}

fn affects_tax_report(tx: &mut Transaction<'_>, move_id: i32) -> Result<bool> {
    let row = tx.query_one(
        "SELECT EXISTS (
           SELECT 1 FROM account_move_line l WHERE l.move_id = $1 AND (
             l.tax_line_id IS NOT NULL
             OR EXISTS (SELECT 1 FROM account_move_line_account_tax_rel r
                         WHERE r.account_move_line_id = l.id)
             OR EXISTS (SELECT 1 FROM account_account_tag_account_move_line_rel r
                          JOIN account_account_tag t ON t.id = r.account_account_tag_id
                         WHERE r.account_move_line_id = l.id AND t.applicability = 'taxes')))",
        &[&move_id],
    )?;
    Ok(row.get(0))
}

/// Moves the accounting date of a draft behind the lock dates, as `_post`
/// does, and refuses it when the new date is locked too.
fn shift_out_of_locked_periods(
    tx: &mut Transaction<'_>,
    ctx: &Context,
    moves: &mut [Move],
    mut drafts: Option<&mut dyn Drafts>,
) -> Result<()> {
    for m in moves {
        let with_tax = affects_tax_report(tx, m.id)?;
        let Some(lock) = violated_lock(tx, m, m.date, with_tax)? else {
            continue;
        };
        let special = tx.query_one(
            "SELECT EXISTS (SELECT 1 FROM account_lock_exception e
                             WHERE e.company_id = ANY($1) AND e.active
                               AND (e.end_datetime IS NULL
                                    OR e.end_datetime >= now() AT TIME ZONE 'UTC')),
                    EXISTS (SELECT 1 FROM account_move_line l
                             JOIN res_company c ON c.id = l.company_id
                            WHERE l.move_id = $2 AND l.currency_id <> c.currency_id),
                    (SELECT taxable_supply_date IS NOT NULL FROM account_move WHERE id = $2)",
            &[&m.company_path, &m.id],
        )?;
        let refuse = |all: &[(usize, &str)]| {
            let is = |(i, _): &&(usize, &str)| special.get::<_, Option<bool>>(*i) == Some(true);
            all.iter().find(is).map_or(Ok(()), |(_, what)| {
                Err(PostError::Unsupported(format!("{what} (move {})", m.id)))
            })
        };
        refuse(&[(0, "an exception to a lock date")])?;
        let highest = match last_name(tx, m, false)? {
            Some(name) => Some(name),
            None => last_name(tx, m, true)?,
        };
        let date = date_after_lock(m, lock, highest.as_deref(), ctx.today);
        let by_rules = match &mut drafts {
            Some(drafts) if m.is_invoice() => drafts.set_date(tx, m.id, date)?,
            _ => false,
        };
        if by_rules {
            m.lines = load_lines(tx, m.id)?;
        } else {
            refuse(&[
                (1, "shifting the date of a foreign-currency move"),
                (2, "shifting the date of a move with a taxable supply date"),
            ])?;
            for table in [
                "account_move SET date = $2 WHERE id",
                "account_move_line SET date = $2 WHERE move_id",
            ] {
                tx.execute(&format!("UPDATE {table} = $1"), &[&m.id, &date])?;
            }
        }
        m.date = date;
        if let Some(name) = named(m.name.as_deref()) {
            if !m.posted_before && !Format::parse(name).matches_date(m.date, m.fiscal) {
                m.name = None;
                // The move is posted before it is numbered, and as a posted
                // move the old name could clash with another one.
                tx.execute(
                    "UPDATE account_move SET name = NULL WHERE id = $1",
                    &[&m.id],
                )?;
            }
        }
        if violated_lock(tx, m, m.date, with_tax)?.is_some() {
            return Err(PostError::Refused([Guard::Locked].into()));
        }
    }
    Ok(())
}

/// `_get_accounting_date` for a violated lock date.
fn date_after_lock(
    m: &Move,
    lock: NaiveDate,
    highest: Option<&str>,
    today: NaiveDate,
) -> NaiveDate {
    let open = lock + Days::new(1);
    let month_end = last_day_of_month(open.year(), open.month());
    let year_end = NaiveDate::from_ymd_opt(open.year(), 12, 31).unwrap_or(open);
    let highest = highest.filter(|n| !n.is_empty());
    let reset = deduce_reset(highest.unwrap_or_default());
    if m.is_sale() || m.kind == "out_receipt" {
        return match reset {
            _ if highest.is_none() => today.min(month_end),
            Reset::Month => today.min(month_end),
            Reset::Year => today.min(year_end),
            _ => open,
        };
    }
    let monthly = matches!(reset, Reset::Month | Reset::YearRangeMonth);
    if highest.is_none() || monthly {
        if (today.year(), today.month()) > (open.year(), open.month()) {
            month_end
        } else {
            open.max(today)
        }
    } else if reset == Reset::Year {
        if today.year() > open.year() {
            year_end
        } else {
            open.max(today)
        }
    } else {
        open
    }
}

/// `_get_last_sequence`: the name to continue, or with `relaxed` a name of an
/// earlier period to take the shape from.
/// Refuses a name [`crate::sequence`] would read differently from Odoo.
fn readable(name: Option<&str>) -> Result<()> {
    match name {
        Some(name) if !is_supported(name) => Err(PostError::Unsupported(format!(
            "the number in the name {name:?}"
        ))),
        _ => Ok(()),
    }
}

fn last_name(tx: &mut Transaction<'_>, m: &Move, relaxed: bool) -> Result<Option<String>> {
    let near = Near {
        id: m.id,
        journal: m.journal.id,
        date: m.date,
        refund: m.is_refund(),
        payment: m.is_payment,
    };
    last_number(tx, &near, relaxed)
}

/// The move whose predecessor in the numbering is wanted.
#[derive(Debug, Clone, Copy)]
pub struct Near {
    /// `account.move` id, 0 for one that is not stored.
    pub id: i32,
    /// `account.journal` id.
    pub journal: i32,
    /// Its accounting date.
    pub date: NaiveDate,
    /// It is a refund.
    pub refund: bool,
    /// It is the entry of a payment.
    pub payment: bool,
}

/// `_get_last_sequence`: the name with the highest number that the name of
/// this move continues. With `relaxed`, that of any period.
///
/// # Errors
///
/// [`PostError::Unsupported`] when this crate does not read the name as Odoo
/// does.
pub fn last_number(tx: &mut Transaction<'_>, m: &Near, relaxed: bool) -> Result<Option<String>> {
    let row = tx.query_one(
        "SELECT COALESCE(j.refund_sequence, FALSE), COALESCE(j.payment_sequence, FALSE),
                c.fiscalyear_last_month::int4, c.fiscalyear_last_day
           FROM account_journal j JOIN res_company c ON c.id = j.company_id WHERE j.id = $1",
        &[&m.journal],
    )?;
    let (refund_sequence, payment_sequence): (bool, bool) = (row.get(0), row.get(1));
    let unsigned = |column: usize| u32::try_from(row.get::<_, i32>(column)).unwrap_or(1);
    let fiscal = FiscalYearEnd {
        month: unsigned(2),
        day: unsigned(3),
    };
    let mut kinds = String::new();
    if refund_sequence {
        let not = if m.refund { "" } else { "NOT " };
        kinds = format!(" AND move_type {not}IN ('out_refund', 'in_refund')");
    }
    let payments = if m.payment {
        " AND origin_payment_id IS NOT NULL"
    } else {
        " AND origin_payment_id IS NULL"
    };
    let mut start = NaiveDate::from_ymd_opt(1, 1, 1).unwrap_or(m.date);
    let mut end = NaiveDate::from_ymd_opt(9999, 12, 31).unwrap_or(m.date);
    let mut excluded = None;
    if !relaxed {
        let both = if payment_sequence {
            format!("{kinds}{payments}")
        } else {
            kinds.clone()
        };
        let near = |filter: &str, order: &str| {
            format!(
                "SELECT name FROM account_move
                  WHERE journal_id = $1 AND id <> $2 AND name IS NOT NULL
                    AND name NOT IN ('/', '') AND ($3::date IS NOT NULL{filter}){both}
                  ORDER BY date {order} LIMIT 1"
            )
        };
        let params: &[&(dyn postgres::types::ToSql + Sync)] = &[&m.journal, &m.id, &m.date];
        let mut model = tx.query_opt(&near(" AND date <= $3", "DESC"), params)?;
        if model.is_none() {
            model = tx.query_opt(&near("", "ASC"), params)?;
        }
        let model: Option<String> = model.map(|r| r.get(0));
        readable(model.as_deref())?;
        let reset = deduce_reset(model.as_deref().unwrap_or_default());
        (start, end) = period(reset, m.date, fiscal);
        excluded = anti_regex(reset);
    }
    if !refund_sequence && payment_sequence {
        kinds = payments.to_string();
    }
    let scope = format!(
        "journal_id = $1 AND name <> '/' AND id <> $2 AND date BETWEEN $3 AND $4
           AND ($5::text IS NULL OR sequence_prefix !~ $5){kinds}"
    );
    let row = tx.query_opt(
        &format!(
            "SELECT name FROM account_move WHERE {scope}
                AND sequence_prefix = (SELECT sequence_prefix FROM account_move
                                        WHERE {scope} ORDER BY id DESC LIMIT 1)
              ORDER BY sequence_number DESC LIMIT 1"
        ),
        &[&m.journal, &m.id, &start, &end, &excluded],
    )?;
    let name: Option<String> = row.and_then(|r| r.get(0));
    readable(name.as_deref())?;
    Ok(name)
}

/// Gives a move the next free number of its journal.
fn assign_name(tx: &mut Transaction<'_>, m: &Move) -> Result<String> {
    let format = if let Some(last) = last_name(tx, m, false)? {
        Format::parse(&last)
    } else {
        let model = match last_name(tx, m, true)? {
            Some(name) if !name.is_empty() => name,
            _ => starting_name(
                Start {
                    journal_code: &m.journal.code,
                    yearly: matches!(m.journal.kind.as_str(), "sale" | "bank" | "cash" | "credit"),
                    refund: m.journal.refund_sequence && m.is_refund(),
                    payment: m.journal.payment_sequence && m.is_payment,
                },
                m.date,
                m.fiscal,
            ),
        };
        Format::parse(&model).restarted(m.date, m.fiscal)
    };
    let mut number = format.seq;
    loop {
        number += 1;
        let name = format.print(number);
        // An Odoo server does not take the journal lock. If it holds this
        // number in an open transaction, the unique index makes this update
        // wait for it, and fail when it commits; the next number is then free
        // or contested in the same way.
        let mut attempt = tx.transaction()?;
        match attempt.execute(
            "UPDATE account_move SET name = $2 WHERE id = $1",
            &[&m.id, &name],
        ) {
            Ok(_) => {
                attempt.commit()?;
                return Ok(name);
            }
            Err(e) if e.code() == Some(&SqlState::UNIQUE_VIOLATION) => attempt.rollback()?,
            Err(e) => return Err(e.into()),
        }
    }
}

struct Neighbour {
    id: i32,
    number: i32,
    posted: bool,
    flagged: bool,
}

fn neighbours(
    tx: &mut Transaction<'_>,
    journal: i32,
    name: &str,
    before: bool,
) -> Result<Vec<Neighbour>> {
    let (prefix, number) = split(name);
    let suffix = Format::parse(name).suffix().to_string();
    let (compare, order) = if before { ("<", "DESC") } else { (">", "ASC") };
    let rows = tx.query(
        &format!(
            "SELECT id, sequence_number, state = 'posted', COALESCE(made_sequence_gap, FALSE)
               FROM account_move
              WHERE journal_id = $1 AND sequence_prefix = $2 AND sequence_number {compare} $3
                AND right(name, length(sequence_number || $4)) = sequence_number || $4
              ORDER BY sequence_number {order} LIMIT 2"
        ),
        &[&journal, &prefix, &number, &suffix],
    )?;
    Ok(rows
        .iter()
        .map(|r| Neighbour {
            id: r.get(0),
            number: r.get(1),
            posted: r.get(2),
            flagged: r.get(3),
        })
        .collect())
}

/// `_update_sequence_made_gap` for a move that is not posted here: flag it and
/// the numbers next to it where one is missing, or where a draft stands behind
/// a posted one. A move that is `leaving` its number leaves a gap behind. A
/// flag set `by_hand`, not by posting, marks a move as changed by a user.
///
/// # Errors
///
/// [`PostError::Unsupported`] when this crate does not read the name as Odoo
/// does.
pub fn mark_gaps(tx: &mut Transaction<'_>, id: i32, leaving: bool, by_hand: bool) -> Result<()> {
    let row = tx.query_one(
        "SELECT journal_id, name, state = 'posted', COALESCE(made_sequence_gap, FALSE)
           FROM account_move WHERE id = $1",
        &[&id],
    )?;
    let name: Option<String> = row.get(1);
    let name = named(name.as_deref()).unwrap_or_default();
    readable(Some(name))?;
    let current = Neighbour {
        id,
        number: split(name).1,
        posted: row.get(2),
        flagged: row.get(3),
    };
    let (before, after) = if name.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        let journal = row.get(0);
        (
            neighbours(tx, journal, name, true)?,
            neighbours(tx, journal, name, false)?,
        )
    };
    let gap = |previous: Option<&Neighbour>, m: &Neighbour, next: Option<&Neighbour>| {
        previous
            .is_some_and(|p| m.number != p.number + 1 || (next.is_some() && !m.posted && p.posted))
    };
    let here = (!leaving).then_some(&current);
    let around = [
        (Some(&current), gap(before.first(), &current, after.first())),
        (
            after.first(),
            after
                .first()
                .is_some_and(|n| (leaving && !before.is_empty()) || gap(here, n, after.get(1))),
        ),
        (
            before.first(),
            before.first().is_some_and(|p| gap(before.get(1), p, here)),
        ),
    ];
    for (m, gap) in around {
        if let Some(m) = m.filter(|m| m.flagged != gap) {
            tx.execute(
                "UPDATE account_move SET made_sequence_gap = $2,
                        is_manually_modified = is_manually_modified OR $3 WHERE id = $1",
                &[&m.id, &gap, &by_hand],
            )?;
        }
    }
    Ok(())
}

/// `_update_sequence_made_gap` for a move that was just posted. `numbered`:
/// the host chose the number, so the move itself cannot have made a gap.
fn update_gap_flags(tx: &mut Transaction<'_>, m: &Move, numbered: bool) -> Result<()> {
    let number = split(m.name.as_deref().unwrap_or_default()).1;
    let name = m.name.as_deref().unwrap_or_default();
    let before = neighbours(tx, m.journal.id, name, true)?;
    let after = neighbours(tx, m.journal.id, name, false)?;
    let mut set = |id: i32, was: Option<bool>, gap: bool| -> Result<()> {
        if was != Some(gap) {
            tx.execute(
                "UPDATE account_move SET made_sequence_gap = $2
                  WHERE id = $1 AND COALESCE(made_sequence_gap, FALSE) <> $2",
                &[&id, &gap],
            )?;
        }
        Ok(())
    };
    let gap = !numbered && before.first().is_some_and(|p| number != p.number + 1);
    set(m.id, None, gap)?;
    if let Some(next) = after.first() {
        let gap = next.number != number + 1 || (after.len() > 1 && !next.posted);
        set(next.id, Some(next.flagged), gap)?;
    }
    if let Some(previous) = before.first() {
        if !numbered || !previous.posted {
            let gap = before
                .get(1)
                .is_some_and(|p| previous.number != p.number + 1 || (!previous.posted && p.posted));
            set(previous.id, Some(previous.flagged), gap)?;
        }
    }
    Ok(())
}

/// Gives a customer invoice its payment reference, and its receivable lines
/// the label that follows from it.
fn write_reference(tx: &mut Transaction<'_>, m: &mut Move) -> Result<()> {
    let has = m
        .payment_reference
        .as_deref()
        .is_some_and(|r| !r.is_empty());
    if m.kind == "out_invoice" && !has {
        m.payment_reference = Some(reference(tx, m)?);
        tx.execute(
            "UPDATE account_move SET payment_reference = $2 WHERE id = $1",
            &[&m.id, &m.payment_reference],
        )?;
    }
    name_installments(tx, m)
}

/// The reference that posting gives an invoice which has none.
///
/// # Errors
///
/// See [`PostError`].
pub fn payment_reference(tx: &mut Transaction<'_>, id: i32) -> Result<String> {
    let moves = load(tx, &[id])?;
    let of = moves.first().ok_or_else(|| {
        PostError::Unsupported(format!("a reference of move {id}, which does not exist"))
    })?;
    reference(tx, of)
}

/// The reference a customer is asked to pay with
/// (`_get_invoice_computed_reference`).
fn reference(tx: &mut Transaction<'_>, m: &Move) -> Result<String> {
    let name = m.name.clone().unwrap_or_default();
    let customer = |tx: &mut Transaction<'_>| -> Result<String> {
        let id = m.partner.unwrap_or_default();
        let own: Option<String> = tx
            .query_one("SELECT ref FROM res_partner WHERE id = $1", &[&id])?
            .get(0);
        let own = own.filter(|r| !r.is_empty());
        Ok(format!("CUST/{}", own.unwrap_or_else(|| id.to_string())))
    };
    let model = (
        m.journal.reference_model.as_str(),
        m.journal.reference_type.as_str(),
    );
    Ok(match model {
        ("odoo", "invoice") => name,
        ("odoo", "partner") => customer(tx)?,
        ("number", "invoice") => crate::reference::digits(&name),
        ("number", "partner") => {
            let customer = customer(tx)?;
            if !has_only_ascii_digits(&customer) {
                return Err(PostError::Unsupported(format!(
                    "the digits of the reference {customer:?} (move {})",
                    m.id
                )));
            }
            crate::reference::digits(&customer)
        }
        ("euro", "invoice") => {
            let code = &m.journal.code;
            let journal = if !code.is_empty() && code.chars().all(|c| c.is_ascii_alphanumeric()) {
                code.clone()
            } else {
                m.journal.id.to_string()
            };
            crate::reference::iso_11649(&format!("{journal}{:06}", m.id))
        }
        ("be", "invoice") => crate::reference::structured(&m.id.to_string()),
        ("be", "partner") => {
            let id = m.partner.unwrap_or_default();
            let own: Option<String> = tx
                .query_one("SELECT ref FROM res_partner WHERE id = $1", &[&id])?
                .get(0);
            let own = own.unwrap_or_default();
            if !has_only_ascii_digits(&own) {
                return Err(PostError::Unsupported(format!(
                    "the digits of the reference {own:?} (move {})",
                    m.id
                )));
            }
            let own = crate::reference::digits(&own);
            crate::reference::structured(&if own.is_empty() { id.to_string() } else { own })
        }
        (model, kind) => {
            return Err(PostError::Unsupported(format!(
                "the payment reference {model}/{kind} (move {})",
                m.id
            )))
        }
    })
}

/// Name the payment term lines by what the invoice is paid with. Numbering a
/// move does that, also when it had its reference before.
fn name_installments(tx: &mut Transaction<'_>, m: &Move) -> Result<()> {
    let given = |text: &Option<String>| text.clone().filter(|t| !t.is_empty());
    let label = match (given(&m.reference), given(&m.payment_reference)) {
        (Some(own), Some(reference)) if own != reference => format!("{own} - {reference}"),
        (_, Some(reference)) => reference,
        (Some(own), None) if m.is_purchase() => own,
        _ => String::new(),
    };
    let installments: i64 = tx
        .query_one(
            "SELECT count(*) FROM account_payment_term_line l
               JOIN account_move m ON m.invoice_payment_term_id = l.payment_id WHERE m.id = $1",
            &[&m.id],
        )?
        .get(0);
    let mut terms: Vec<&Line> = m
        .lines
        .iter()
        .filter(|l| l.display_type == "payment_term")
        .collect();
    terms.sort_by_key(|l| (l.maturity.unwrap_or(NaiveDate::MAX), l.id));
    for (i, line) in terms.iter().enumerate() {
        let text = if installments > 1 {
            let numbered = format!("{label} installment #{}", i + 1);
            numbered.trim_start().to_owned()
        } else {
            label.clone()
        };
        // Without a label the line keeps the one it has.
        if text.is_empty() {
            continue;
        }
        tx.execute(
            "UPDATE account_move_line SET name = $2 WHERE id = $1",
            &[&line.id, &text],
        )?;
    }
    Ok(())
}

/// Which of these reverse a posted move. That is asked before they are posted
/// too.
fn reversing(tx: &mut Transaction<'_>, ids: &[i32]) -> Result<Vec<i32>> {
    let row = tx.query_one(
        "SELECT COALESCE(array_agg(m.id ORDER BY array_position($1, m.id)), '{}')
               FROM account_move m JOIN account_move o ON o.id = m.reversed_entry_id
              WHERE m.id = ANY($1) AND o.state = 'posted'",
        &[&ids],
    )?;
    Ok(row.get(0))
}

/// The posted exchange difference entries of what these moves are reconciled
/// with.
fn entries_of(tx: &mut Transaction<'_>, ids: &[i32]) -> Result<Vec<i32>> {
    let row = tx.query_one(
            "SELECT COALESCE(array_agg(DISTINCT p.exchange_move_id), '{}')
               FROM account_move_line l
               JOIN account_partial_reconcile p ON l.id IN (p.debit_move_id, p.credit_move_id)
               JOIN account_move_line o ON o.id IN (p.debit_move_id, p.credit_move_id) AND o.id <> l.id
              WHERE l.move_id = ANY($1) AND o.parent_state = 'posted' AND p.exchange_move_id <> ALL($1)",
            &[&ids],
        )?;
    Ok(row.get(0))
}

/// Counts the posted documents on their partners (`_increase_rank`).
fn raise_partner_ranks(tx: &mut Transaction<'_>, moves: &[Move]) -> Result<()> {
    let mut counts: BTreeMap<(&str, i32), i32> = BTreeMap::new();
    for m in moves {
        if m.is_receipt() {
            continue;
        }
        let mut count = |rank: &'static str, partner: i32| {
            *counts.entry((rank, partner)).or_default() += 1;
        };
        if m.is_invoice() {
            if let Some(partner) = m.partner {
                let rank = if m.is_sale() {
                    "customer_rank"
                } else {
                    "supplier_rank"
                };
                count(rank, partner);
            }
            continue;
        }
        for (rank, account_type) in [
            ("customer_rank", "asset_receivable"),
            ("supplier_rank", "liability_payable"),
        ] {
            let partners: BTreeSet<i32> = m
                .lines
                .iter()
                .filter(|l| l.account_type.as_deref() == Some(account_type))
                .filter_map(|l| l.partner)
                .collect();
            for partner in partners {
                count(rank, partner);
            }
        }
    }
    for ((rank, partner), n) in counts {
        tx.execute(
            &format!(
                "UPDATE res_partner SET {rank} = COALESCE({rank}, 0) + $2
                  WHERE id = $1 OR id = (SELECT commercial_partner_id FROM res_partner WHERE id = $1)"
            ),
            &[&partner, &n],
        )?;
    }
    Ok(())
}

/// Hashes what is posted and not hashed yet in each hashed journal and
/// sequence prefix, up to the last move of this call (`_hash_moves`).
fn hash_chains(tx: &mut Transaction<'_>, moves: &[Move]) -> Result<()> {
    let mut last: BTreeMap<(i32, String), (i32, &Move)> = BTreeMap::new();
    for m in moves.iter().filter(|m| m.journal.hashed) {
        let (prefix, number) = split(m.name.as_deref().unwrap_or_default());
        let entry = last.entry((m.journal.id, prefix)).or_insert((number, m));
        if number > entry.0 {
            *entry = (number, m);
        }
    }
    for ((journal, prefix), (number, m)) in last {
        let reset = deduce_reset(m.name.as_deref().unwrap_or_default());
        let (start, end) = period(reset, m.date, m.fiscal);
        let hashed = tx.query_opt(
            "SELECT sequence_number, inalterable_hash FROM account_move
              WHERE journal_id = $1 AND sequence_prefix = $2 AND inalterable_hash IS NOT NULL
                AND date BETWEEN $3 AND $4
              ORDER BY sequence_number DESC LIMIT 1",
            &[&journal, &prefix, &start, &end],
        )?;
        let after: Option<i32> = hashed.as_ref().map(|r| r.get(0));
        let previous: Option<String> = hashed.as_ref().map(|r| r.get(1));
        let open = tx.query(
            "SELECT id, name, sequence_number, date::text, journal_id, company_id,
                    statement_line_id IS NOT NULL
               FROM account_move
              WHERE journal_id = $1 AND sequence_prefix = $2 AND state = 'posted'
                AND inalterable_hash IS NULL AND sequence_number <= $3
                AND sequence_number > COALESCE($4::int4, -1)
              ORDER BY sequence_number",
            &[&journal, &prefix, &number, &after],
        )?;
        let numbers: Vec<i32> = open.iter().map(|r| r.get(2)).collect();
        let first = after.map_or_else(|| numbers.first().copied(), |n| Some(n + 1));
        let contiguous = first.is_some_and(|first| numbers.iter().copied().eq(first..=number));
        // Nothing to hash: a later number is hashed already.
        if !contiguous || numbers.is_empty() {
            return Err(PostError::Refused([Guard::ChainGap].into()));
        }
        if open.iter().any(|r| r.get(6)) {
            return Err(PostError::Unsupported(
                "hashing a bank statement line".to_string(),
            ));
        }
        let mut chain = Chain::after(previous.as_deref());
        for r in open {
            let id: i32 = r.get(0);
            let record = hash_record(tx, &r)?;
            tx.execute(
                "UPDATE account_move SET inalterable_hash = $2 WHERE id = $1",
                &[&id, &chain.push(&record)],
            )?;
        }
    }
    Ok(())
}

/// The fields of hash version 4, each as Python's `str` prints it.
fn hash_record(tx: &mut Transaction<'_>, m: &Row) -> Result<Record> {
    // `str(False)`: an empty field of a record reads as False.
    let or_false = |v: Option<String>| v.unwrap_or_else(|| "False".to_string());
    let id = |v: Option<i32>| or_false(v.map(|i| i.to_string()));
    let mut record = Record::from([
        ("name".to_string(), or_false(m.get(1))),
        ("date".to_string(), m.get(3)),
        ("journal_id".to_string(), id(m.get(4))),
        ("company_id".to_string(), id(m.get(5))),
    ]);
    let names: BTreeMap<i32, Option<String>> = tx
        .query(
            "SELECT id, name FROM account_move_line WHERE move_id = $1",
            &[&m.get::<_, i32>(0)],
        )?
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect();
    for line in load_lines(tx, m.get(0))? {
        let mut put = |field: &str, value: String| {
            record.insert(format!("line_{}_{field}", line.id), value);
        };
        put("name", or_false(names.get(&line.id).cloned().flatten()));
        put("debit", float_repr(line.debit, line.digits));
        put("credit", float_repr(line.credit, line.digits));
        put("account_id", id(line.account));
        put("partner_id", id(line.partner));
    }
    Ok(record)
}
