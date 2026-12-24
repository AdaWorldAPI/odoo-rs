//! Drafts in Odoo's own PostgreSQL schema: read one with what it refers to,
//! change it, and write back what became different.
//!
//! Which rows are read is a table (`rows.tsv`), and so is which drafts are
//! refused (`refused.tsv`). Columns, their kinds and the tables of many2many
//! fields come from Odoo's registry.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::rc::Rc;

use chrono::NaiveDate;
use od_orm::Field;
use postgres::Transaction;
use ruff_python_polyfill::{ops, Date, Dict, Env, Exc, Value, R};
use serde_json::{json, Map, Value as Json};

use crate::reconcile::{FULL, PARTIAL, POSTED};
use crate::{
    names, Change, Invoices, BY_HAND, EXCEPTIONS, LEAVING, LINE, MOVE, NUMBERS, PROJECTS,
    RENUMBERED, UNCHECKED, WANTED,
};

const ROWS: &str = include_str!("rows.tsv");
const REFUSED: &str = include_str!("refused.tsv");

/// Kinds of fields that no rule for a draft reads. One that does is an error.
const NOT_READ: &[&str] = &["datetime", "properties", "properties_definition", "binary"];

/// Fields of a move whose change is more than a change: it posts the move,
/// numbers it, approves it or moves its tax amounts.
const NOT_WRITTEN: &[&str] = &["checked", "name", "posted_before", "state", "tax_totals"];

/// New records have ids from here on until they are stored. PostgreSQL has none
/// that high, so none is mistaken for one that was not loaded.
const NEW: i64 = 1 << 32;

/// Why a draft was not changed. Nothing is written then.
#[derive(Debug)]
pub enum EditError {
    /// Odoo raises this too.
    Refused(Exc),
    /// Odoo does something here that is not here.
    Unsupported(String),
    Database(postgres::Error),
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(e) => write!(f, "refused: {e}"),
            Self::Unsupported(what) => write!(f, "unsupported: {what}"),
            Self::Database(e) => match e.as_db_error() {
                Some(e) => write!(f, "database: {e}"),
                None => write!(f, "database: {e}"),
            },
        }
    }
}

impl std::error::Error for EditError {}

impl From<postgres::Error> for EditError {
    fn from(e: postgres::Error) -> Self {
        Self::Database(e)
    }
}

impl From<Exc> for EditError {
    fn from(e: Exc) -> Self {
        // Any other exception is a fault here, not Odoo's answer.
        if e.kind.starts_with("odoo.exceptions.") || &*e.kind == "ZeroDivisionError" {
            Self::Refused(e)
        } else {
            Self::Unsupported(e.to_string())
        }
    }
}

type Done<T> = Result<T, EditError>;

/// Who changes a draft, and when.
#[derive(Debug, Clone, Copy)]
pub struct Context {
    pub user: i32,
    pub today: Date,
    /// Python 3.x adds and rounds as this one does.
    pub python_minor: u8,
}

fn unsupported<T>(what: impl Into<String>) -> Done<T> {
    Err(EditError::Unsupported(what.into()))
}

fn table_rows(table: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    table
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
}

/// The columns of the tables in use, with their types.
type Columns = BTreeMap<String, BTreeMap<String, String>>;

fn columns(tx: &mut Transaction<'_>) -> Done<Columns> {
    let mut out = Columns::new();
    for row in tx.query(
        "SELECT table_name::text, column_name::text, udt_name::text
           FROM information_schema.columns WHERE table_schema = current_schema",
        &[],
    )? {
        out.entry(row.get(0))
            .or_default()
            .insert(row.get(1), row.get(2));
    }
    Ok(out)
}

fn table_of(model: &str) -> String {
    model.replace('.', "_")
}

/// A draft read from the database.
struct Draft {
    invoices: Invoices,
    columns: Columns,
    /// Ids from here on are of records that are new.
    new_from: i64,
    /// What was read of the move and its lines, `None` for NULL.
    before: BTreeMap<(&'static str, i64), BTreeMap<String, Option<Value>>>,
}

/// Change an invoice: its own values, then commands on its invoice lines, as
/// `account.move.write` takes them. Of a posted one, few fields change.
///
/// The transaction is the caller's. After an error it must be rolled back.
pub fn edit(
    tx: &mut Transaction<'_>,
    context: Context,
    id: i32,
    values: &Value,
    changes: Vec<Change>,
) -> Done<()> {
    let given = |change: &Change| match change {
        Change::Create(values) | Change::Update(_, values) => Some(values.clone()),
        Change::Delete(_) => None,
    };
    let lines: Vec<Value> = changes.iter().filter_map(given).collect();
    let stored = id;
    let id = i64::from(id);
    let start = |tx: &mut Transaction<'_>| read(tx, context, id, values, &changes);
    // Any `write` on a move marks it so.
    let mut all = Dict::default();
    ops::update(&mut all, values)?;
    all.insert(Value::str("is_manually_modified"), Value::Bool(true))?;
    let all = Value::dict(all);
    let (draft, ()) = change(tx, stored, start, |draft| {
        draft.can_store(values, &lines)?;
        Ok(draft.invoices.write(id, &all, changes.clone())?)
    })?;
    draft.write_back(tx, context, id)?;
    // It may have become one of those left alone.
    refuse(tx, stored, &["not a draft"])
}

/// Create a draft invoice of a company with the values a user gives it and its
/// lines, as `account.move.create` takes them. The answer is its id.
///
/// The transaction is the caller's. After an error it must be rolled back.
pub fn create(
    tx: &mut Transaction<'_>,
    context: Context,
    company: i32,
    values: &Value,
    lines: Vec<Value>,
) -> Done<i32> {
    let given = names(values)?;
    let lines: Vec<Change> = lines.into_iter().map(Change::Create).collect();
    let mut partners = ids_given(&lines, "partner_id");
    partners.extend(id_given(values, "partner_id"));
    let read = Read {
        moves: Vec::new(),
        company,
        products: ids_given(&lines, "product_id"),
        partners,
        user: context.user,
        defaults: defaults(tx, company)?,
    };
    let lines = lines.into_iter().filter_map(|line| match line {
        Change::Create(values) => Some(values),
        _ => None,
    });
    let lines: Vec<Value> = lines.collect();
    let start = |tx: &mut Transaction<'_>| open(tx, context, &read);
    let (draft, id) = change(tx, 0, start, |draft| {
        draft.can_store(values, &lines)?;
        Ok(draft.invoices.create(values, &given, lines.clone())?)
    })?;
    let stored = int(draft.write_back(tx, context, id)?)?;
    // Whether it is one of those left alone is known now that it is there.
    check(tx, stored)?;
    Ok(stored)
}

/// What `od-posting` could not say.
fn asked(e: od_posting::PostError) -> EditError {
    match e {
        od_posting::PostError::Db(e) => EditError::Database(e),
        other => EditError::Unsupported(other.to_string()),
    }
}

/// Change a draft in memory. A rule may ask for the last number before a date
/// that the change itself brought about; then it is looked up, and the change
/// starts again from what is stored.
fn change<T>(
    tx: &mut Transaction<'_>,
    id: i32,
    start: impl Fn(&mut Transaction<'_>) -> Done<Draft>,
    act: impl Fn(&Draft) -> Done<T>,
) -> Done<(Draft, T)> {
    let mut known = Dict::default();
    loop {
        let draft = start(tx)?;
        let store = &draft.invoices.store;
        store.note(NUMBERS, 0, Value::dict(known.clone()));
        let failed = match act(&draft) {
            Ok(done) => return Ok((draft, done)),
            Err(e) => e,
        };
        let wanted = store.noted(WANTED, 0);
        if let Some(Value::Int(of)) = wanted {
            let reference = od_posting::payment_reference(tx, int(of)?).map_err(asked)?;
            known.insert(Value::Int(of), Value::str(reference))?;
            continue;
        }
        let Some(wanted @ Value::Tuple(parts)) = &wanted else {
            return Err(failed);
        };
        let [Value::Int(journal), Value::Date(date), refund, relaxed] = &**parts else {
            return Err(failed);
        };
        let near = od_posting::Near {
            id,
            journal: int(*journal)?,
            date: date.to_string().parse().map_err(|_| failed)?,
            refund: refund.truthy(),
            payment: false,
        };
        let number = od_posting::last_number(tx, &near, relaxed.truthy()).map_err(asked)?;
        known.insert(wanted.clone(), number.map_or(Value::None, Value::str))?;
    }
}

/// Post drafts as `action_post` does: number them, book their analytic lines,
/// and hash them where the journal asks for it. All of them or none.
///
/// The transaction is the caller's. After an error it must be rolled back.
pub fn post(
    tx: &mut Transaction<'_>,
    context: Context,
    poster: &od_posting::Context,
    ids: &[i32],
) -> Result<Vec<od_posting::Posted>, od_posting::PostError> {
    od_posting::post_within(tx, poster, ids, &mut Rules(context, false))
}

/// Odoo's compiled rules, for what posting changes in drafts, and whether those
/// that reverse a move cancel it.
struct Rules(Context, bool);

impl od_posting::Drafts for Rules {
    fn set_date(
        &mut self,
        tx: &mut Transaction<'_>,
        id: i32,
        date: NaiveDate,
    ) -> Result<bool, od_posting::PostError> {
        match check(tx, id) {
            Err(EditError::Unsupported(_)) => return Ok(false),
            other => other.map_err(posting)?,
        }
        let mut values = Dict::default();
        let set = |tx: &mut Transaction<'_>| -> Done<bool> {
            values.insert(
                Value::str("date"),
                Value::Date(Date::parse(&date.to_string())?),
            )?;
            let values = Value::dict(values);
            let start = |tx: &mut Transaction<'_>| read(tx, self.0, id.into(), &values, &[]);
            let (draft, ()) = change(tx, id, start, |draft| {
                Ok(draft.invoices.write(id.into(), &values, Vec::new())?)
            })?;
            draft.write_back(tx, self.0, id.into())?;
            Ok(true)
        };
        set(tx).map_err(posting)
    }

    fn date_invoice(
        &mut self,
        tx: &mut Transaction<'_>,
        id: i32,
        date: NaiveDate,
    ) -> Result<bool, od_posting::PostError> {
        match check(tx, id) {
            Err(EditError::Unsupported(_)) => return Ok(false),
            other => other.map_err(posting)?,
        }
        let set = |tx: &mut Transaction<'_>| -> Done<bool> {
            let created: NaiveDate = tx
                .query_one(
                    "SELECT create_date::date FROM account_move WHERE id = $1",
                    &[&id],
                )?
                .get(0);
            let (date, created) = (
                Date::parse(&date.to_string())?,
                Date::parse(&created.to_string())?,
            );
            let start = |tx: &mut Transaction<'_>| read(tx, self.0, id.into(), &Value::None, &[]);
            let (draft, ()) = change(tx, id, start, |draft| {
                Ok(draft.invoices.date_invoice(id.into(), date, created)?)
            })?;
            draft.write_back(tx, self.0, id.into())?;
            Ok(true)
        };
        set(tx).map_err(posting)
    }

    fn book(&mut self, tx: &mut Transaction<'_>, ids: &[i32]) -> Result<(), od_posting::PostError> {
        book(tx, self.0, ids).map_err(posting)
    }

    fn reverse(
        &mut self,
        tx: &mut Transaction<'_>,
        ids: &[i32],
    ) -> Result<(), od_posting::PostError> {
        let mut reconcile = || -> Done<()> {
            let of: Vec<i32> = tx
                .query_one(
                    "SELECT array_agg(reversed_entry_id) || $1 FROM account_move WHERE id = ANY($1)",
                    &[&ids],
                )?
                .get(0);
            let ids: Vec<i64> = ids.iter().map(|id| i64::from(*id)).collect();
            matching(tx, self.0, &of, |draft| {
                draft.invoices.reconcile_reversed(&ids, self.1)
            })
        };
        reconcile().map_err(posting)
    }
}

fn posting(e: EditError) -> od_posting::PostError {
    match e {
        EditError::Database(e) => od_posting::PostError::Db(e),
        other => od_posting::PostError::Unsupported(other.to_string()),
    }
}

/// The totals of a move depend on its state, so posting computes them again.
/// Then `_create_analytic_lines`: an analytic line for each part of a journal
/// item that is distributed.
fn book(tx: &mut Transaction<'_>, context: Context, ids: &[i32]) -> Done<()> {
    let mut all = Vec::new();
    for id in ids {
        let row = tx.query_one(
            "SELECT m.company_id, m.move_type <> 'entry',
                    EXISTS (SELECT 1 FROM account_move_line l WHERE l.move_id = m.id
                      AND jsonb_typeof(l.analytic_distribution) = 'object' AND l.analytic_distribution <> '{}')
               FROM account_move m WHERE m.id = $1",
            &[id],
        )?;
        let (invoice, distributed): (bool, bool) = (row.get(1), row.get(2));
        if !invoice && !distributed {
            continue;
        }
        let near = lock_near(tx, &[*id])?;
        let read = needed(tx, context, &near, row.get(0))?;
        let draft = open(tx, context, &read)?;
        if invoice {
            draft.invoices.total_as_posted(i64::from(*id))?;
            draft.write_back(tx, context, i64::from(*id))?;
        }
        if !distributed {
            continue;
        }
        for line in draft.invoices.lines(i64::from(*id))? {
            all.extend(draft.invoices.analytic_lines(line)?);
        }
    }
    for values in all {
        insert_analytic_line(tx, context, &values)?;
    }
    Ok(())
}

fn insert_analytic_line(tx: &mut Transaction<'_>, context: Context, values: &Value) -> Done<()> {
    let mut row = Map::new();
    for name in names(values)? {
        let value = values.with_dict(|d| d.get(&Value::Str(Rc::clone(&name))).cloned());
        let value = match value {
            Some(Value::Date(d)) => json!(d.to_string()),
            Some(Value::Bool(false)) | None => Json::Null,
            Some(value) => encode_json(&value)?,
        };
        row.insert(name.to_string(), value);
    }
    tx.execute(
        "INSERT INTO account_analytic_line
         SELECT r.*
           FROM account_move_line l JOIN res_company c ON c.id = l.company_id,
                jsonb_populate_record(NULL::account_analytic_line, $1::text::jsonb || jsonb_build_object(
                   'id', nextval(pg_get_serial_sequence('account_analytic_line', 'id')),
                   'journal_id', l.journal_id, 'currency_id', c.currency_id,
                   'create_uid', $2::int, 'write_uid', $2::int,
                   'create_date', now() AT TIME ZONE 'UTC', 'write_date', now() AT TIME ZONE 'UTC')) r
          WHERE l.id = ($1::text::jsonb ->> 'move_line_id')::int",
        &[&Json::Object(row).to_string(), &context.user],
    )?;
    Ok(())
}

/// Reset posted or cancelled invoices to draft, as `button_draft` does.
///
/// The transaction is the caller's. After an error it must be rolled back.
pub fn reset(tx: &mut Transaction<'_>, context: Context, ids: &[i32]) -> Done<()> {
    let refused = |what: &str| Exc::new("odoo.exceptions.UserError", what);
    let rows = tx.query(
        "SELECT m.id, m.state IN ('posted', 'cancel'),
                EXISTS (SELECT 1 FROM account_partial_reconcile p WHERE p.exchange_move_id = m.id),
                m.tax_cash_basis_rec_id IS NOT NULL OR m.tax_cash_basis_origin_move_id IS NOT NULL,
                COALESCE(m.inalterable_hash, '') <> '',
                m.auto_post_origin_id IS NOT NULL,
                EXISTS (SELECT 1 FROM ir_attachment a WHERE a.res_model = 'account.move'
                           AND a.res_id = m.id AND a.res_field = 'invoice_pdf_report_file')
           FROM account_move m WHERE m.id = ANY($1) ORDER BY array_position($1, m.id) FOR UPDATE",
        &[&ids],
    )?;
    if rows.len() != ids.len() {
        return unsupported("a move id that is missing or given twice");
    }
    if rows.iter().any(|row| !row.get::<_, bool>(1)) {
        let what = "Only posted/cancelled journal entries can be reset to draft.";
        return Err(refused(what).into());
    }
    for row in &rows {
        for (column, what) in [
            (
                2,
                "You cannot reset to draft an exchange difference journal entry.",
            ),
            (
                3,
                "You cannot reset to draft a tax cash basis journal entry.",
            ),
            (4, "You cannot reset to draft a locked journal entry."),
        ] {
            if row.get(column) {
                return Err(refused(what).into());
            }
        }
        for (column, what) in [(5, "a recurring invoice"), (6, "an invoice with its PDF")] {
            if row.get(column) {
                return unsupported(format!("{what} (move {})", row.get::<_, i32>(0)));
            }
        }
    }
    tx.execute(
        "DELETE FROM account_analytic_line WHERE move_line_id IN (SELECT id FROM account_move_line WHERE move_id = ANY($1))",
        &[&ids],
    )?;
    for id in ids {
        set_state(tx, context, *id, &[("state", "draft")])?;
    }
    tx.execute(
        "UPDATE account_move SET sending_data = NULL WHERE id = ANY($1) AND sending_data IS NOT NULL",
        &[&ids],
    )?;
    Ok(())
}

/// Cancel invoices, as `button_cancel` does. Posted ones are drafts first.
///
/// The transaction is the caller's. After an error it must be rolled back.
pub fn cancel(tx: &mut Transaction<'_>, context: Context, ids: &[i32]) -> Done<()> {
    // Nobody posts one between the question for its state and the answer.
    tx.execute(
        "SELECT 1 FROM account_move WHERE id = ANY($1) ORDER BY id FOR UPDATE",
        &[&ids],
    )?;
    let states = |tx: &mut Transaction<'_>, state: &str| -> Done<Vec<i32>> {
        let row = tx.query_one(
            "SELECT COALESCE(array_agg(id ORDER BY array_position($1, id)), '{}') FROM account_move WHERE id = ANY($1) AND state = $2",
            &[&ids, &state],
        )?;
        Ok(row.get(0))
    };
    let posted = states(tx, "posted")?;
    if !posted.is_empty() {
        reset(tx, context, &posted)?;
    }
    if states(tx, "draft")?.len() != ids.len() {
        let what = "Only draft journal entries can be cancelled.";
        return Err(Exc::new("odoo.exceptions.UserError", what).into());
    }
    let reconciled: Vec<i32> = tx
        .query_one(
            "SELECT COALESCE(array_agg(l.id ORDER BY l.id), '{}') FROM account_move_line l
              WHERE l.move_id = ANY($1) AND EXISTS (
                    SELECT 1 FROM account_partial_reconcile p WHERE l.id IN (p.debit_move_id, p.credit_move_id))",
            &[&ids],
        )?
        .get(0);
    if !reconciled.is_empty() {
        unreconcile(tx, context, &reconciled)?;
    }
    for id in ids {
        set_state(
            tx,
            context,
            *id,
            &[("auto_post", "no"), ("state", "cancel")],
        )?;
    }
    Ok(())
}

/// Write the state of a move, with what follows from it.
fn set_state(tx: &mut Transaction<'_>, context: Context, id: i32, to: &[(&str, &str)]) -> Done<()> {
    let mut values = Dict::default();
    for (name, value) in to {
        values.insert(Value::str(*name), Value::str(*value))?;
    }
    values.insert(Value::str("is_manually_modified"), Value::Bool(true))?;
    let values = Value::dict(values);
    refuse(tx, id, &["not a draft"])?;
    let start = |tx: &mut Transaction<'_>| {
        let near = lock_near(tx, &[id])?;
        let company = tx.query_one("SELECT company_id FROM account_move WHERE id = $1", &[&id])?;
        let read = needed(tx, context, &near, company.get(0))?;
        open(tx, context, &read)
    };
    let (draft, ()) = change(tx, id, start, |draft| {
        Ok(draft.invoices.write(id.into(), &values, Vec::new())?)
    })?;
    draft.write_back(tx, context, id.into())?;
    Ok(())
}

/// Reconcile journal items with each other, as `account.move.line.reconcile`
/// does.
///
/// The transaction is the caller's. After an error it must be rolled back.
pub fn reconcile(tx: &mut Transaction<'_>, context: Context, lines: &[i32]) -> Done<()> {
    let own = moves_of(tx, lines)?;
    let lines: Vec<i64> = lines.iter().map(|id| i64::from(*id)).collect();
    matching(tx, context, &own, |draft| draft.invoices.reconcile(&lines))
}

/// Undo every reconciliation of journal items, as
/// `account.move.line.remove_move_reconcile` does. An exchange difference entry
/// that belongs to one is reversed.
///
/// The transaction is the caller's. After an error it must be rolled back.
pub fn unreconcile(tx: &mut Transaction<'_>, context: Context, lines: &[i32]) -> Done<()> {
    let own = moves_of(tx, lines)?;
    let lines: Vec<i64> = lines.iter().map(|id| i64::from(*id)).collect();
    matching(tx, context, &own, |draft| {
        draft.invoices.unreconcile(&lines)
    })
}

fn moves_of(tx: &mut Transaction<'_>, lines: &[i32]) -> Done<Vec<i32>> {
    let row = tx.query_one(
        "SELECT COALESCE(array_agg(DISTINCT move_id), '{}'), count(*) FROM account_move_line WHERE id = ANY($1)",
        &[&lines],
    )?;
    if usize::try_from(row.get::<_, i64>(1)).ok() != Some(lines.len()) {
        return unsupported("a journal item that is missing or given twice");
    }
    Ok(row.get(0))
}

/// Change what is reconciled of the items of moves.
fn matching(
    tx: &mut Transaction<'_>,
    context: Context,
    own: &[i32],
    act: impl Fn(&Draft) -> R<()>,
) -> Done<()> {
    let near = lock_near(tx, own)?;
    let row = tx.query_one(
        "SELECT COALESCE(array_agg(DISTINCT company_id), '{}'), count(*) FILTER (WHERE id = ANY($2))
           FROM account_move WHERE id = ANY($1)",
        &[&near, &own],
    )?;
    let (companies, found): (Vec<i32>, i64) = (row.get(0), row.get(1));
    if usize::try_from(found).ok() != Some(own.len()) || own.is_empty() {
        return unsupported("a move id that is missing or given twice");
    }
    let [company] = companies[..] else {
        return unsupported("journal items of several companies");
    };
    for id in own {
        refuse(
            tx,
            *id,
            &["not a draft", "not an invoice", "with a fiscal position"],
        )?;
    }
    let start = |tx: &mut Transaction<'_>| {
        let read = needed(tx, context, &near, company)?;
        open(tx, context, &read)
    };
    let (draft, ()) = change(tx, 0, start, |draft| Ok(act(draft)?))?;
    draft.write_back(tx, context, i64::from(own[0]))?;
    Ok(())
}

/// Lock moves, and with them every move whose items are reconciled with theirs,
/// near or far, and the entries that such a reconciliation made.
fn lock_near(tx: &mut Transaction<'_>, own: &[i32]) -> Done<Vec<i32>> {
    let mut locked = Vec::new();
    loop {
        let near: Vec<i32> = tx
            .query_one(
                "WITH RECURSIVE near(id) AS (
                   SELECT unnest($1::int[]) UNION
                   SELECT made.id FROM near JOIN account_move_line l ON l.move_id = near.id
                     JOIN account_partial_reconcile p ON l.id IN (p.debit_move_id, p.credit_move_id)
                    CROSS JOIN LATERAL (
                     SELECT move_id FROM account_move_line WHERE id IN (p.debit_move_id, p.credit_move_id) UNION ALL
                     SELECT id FROM account_move WHERE id = p.exchange_move_id OR tax_cash_basis_rec_id = p.id) made(id))
                 SELECT COALESCE(array_agg(id ORDER BY id), '{}') FROM near",
                &[&own],
            )?
            .get(0);
        // While this waited for a lock, another reconciliation may have ended.
        if near == locked {
            return Ok(near);
        }
        tx.execute(
            "SELECT 1 FROM account_move WHERE id = ANY($1) ORDER BY id FOR UPDATE",
            &[&near],
        )?;
        locked = near;
    }
}

/// Refuse the drafts of `refused.tsv`.
fn check(tx: &mut Transaction<'_>, id: i32) -> Done<()> {
    refuse(tx, id, &[])
}

/// Refuse the moves of `refused.tsv`, but for these reasons.
fn refuse(tx: &mut Transaction<'_>, id: i32, except: &[&str]) -> Done<()> {
    for line in table_rows(REFUSED) {
        let [what, condition] = line[..] else {
            return unsupported(format!("refused.tsv: {line:?}"));
        };
        if except.contains(&what) {
            continue;
        }
        let sql = format!(
            "SELECT COALESCE(({condition}), FALSE) FROM account_move m
               JOIN account_journal j ON j.id = m.journal_id JOIN res_company c ON c.id = m.company_id
               LEFT JOIN res_partner p ON p.id = m.partner_id WHERE m.id = $1"
        );
        if tx.query_one(&sql, &[&id])?.get(0) {
            return unsupported(format!("an invoice {what} (move {id})"));
        }
    }
    Ok(())
}

fn read(
    tx: &mut Transaction<'_>,
    context: Context,
    id: i64,
    values: &Value,
    changes: &[Change],
) -> Done<Draft> {
    let id = int(id)?;
    let Some(row) = tx.query_opt(
        "SELECT company_id FROM account_move WHERE id = $1 FOR UPDATE",
        &[&id],
    )?
    else {
        return unsupported(format!("move {id} does not exist"));
    };
    let Some(company) = row.get::<_, Option<i32>>(0) else {
        return unsupported(format!("move {id} has no company"));
    };
    refuse(tx, id, &["not a draft"])?;
    let near = lock_near(tx, &[id])?;
    let mut read = needed(tx, context, &near, company)?;
    read.products.extend(ids_given(changes, "product_id"));
    read.partners.extend(ids_given(changes, "partner_id"));
    read.partners.extend(id_given(values, "partner_id"));
    open(tx, context, &read)
}

/// What moves refer to.
fn needed(tx: &mut Transaction<'_>, context: Context, ids: &[i32], company: i32) -> Done<Read> {
    let row = tx.query_one(
        "SELECT array_remove(array_agg(DISTINCT l.product_id), NULL),
                array_remove(array_agg(DISTINCT l.partner_id) || array_agg(DISTINCT m.partner_id) || array_agg(DISTINCT m.commercial_partner_id), NULL)
           FROM account_move m LEFT JOIN account_move_line l ON l.move_id = m.id
          WHERE m.id = ANY($1)",
        &[&ids],
    )?;
    Ok(Read {
        moves: ids.to_vec(),
        company,
        products: row.get(0),
        partners: row.get(1),
        user: context.user,
        defaults: defaults(tx, company)?,
    })
}

/// Load what `rows.tsv` says.
fn open(tx: &mut Transaction<'_>, context: Context, read: &Read) -> Done<Draft> {
    let columns = columns(tx)?;
    let whole = |line: Vec<&str>| {
        let list = match line[1] {
            "search" => "search",
            field => field.strip_prefix("one2many ")?,
        };
        Some((line[0].to_owned(), list.to_owned()))
    };
    let invoices = Invoices::with(
        i64::from(read.company),
        i64::from(read.user),
        Some(context.today),
        context.python_minor,
        Some(table_rows(ROWS).filter_map(whole).collect()),
    )
    .map_err(EditError::Unsupported)?;
    let mut draft = Draft {
        invoices,
        columns,
        new_from: 0,
        before: BTreeMap::new(),
    };
    for line in table_rows(ROWS).filter(|line| line[1] == "*") {
        draft.load(tx, read, line[0], line[2])?;
    }
    draft.load_exceptions(tx)?;
    let projects = tx.query_opt(
        "SELECT value FROM ir_config_parameter WHERE key = 'analytic.project_plan'",
        &[],
    )?;
    let projects = projects.and_then(|row| row.get::<_, Option<String>>(0)?.parse().ok());
    if let Some(id) = projects {
        draft.invoices.store.note(PROJECTS, 0, Value::Int(id));
    }
    let unchecked = od_posting::unchecked_until(tx).map_err(asked)?;
    let unchecked = Value::Date(Date::parse(&unchecked.to_string())?);
    draft.invoices.store.note(UNCHECKED, 0, unchecked);
    draft.invoices.store.number_from(NEW);
    draft.new_from = draft.invoices.store.next_id();
    Ok(draft)
}

/// The record a many2one is given.
fn id_given(values: &Value, name: &str) -> Option<i32> {
    match values.with_dict(|d| d.get(&Value::str(name)).cloned())? {
        Value::Int(id) => i32::try_from(id).ok(),
        Value::Records(r) => r.ids.first().and_then(|id| i32::try_from(*id).ok()),
        _ => None,
    }
}

fn ids_given(changes: &[Change], name: &str) -> Vec<i32> {
    let values = changes.iter().filter_map(|change| match change {
        Change::Create(values) | Change::Update(_, values) => Some(values),
        Change::Delete(_) => None,
    });
    values.filter_map(|values| id_given(values, name)).collect()
}

/// The values of company dependent fields where a record has none, by model
/// and field, as JSON text.
type Defaults = BTreeMap<(String, String), String>;

fn defaults(tx: &mut Transaction<'_>, company: i32) -> Done<Defaults> {
    let rows = tx.query(
        "SELECT DISTINCT ON (f.model, f.name) f.model::text, f.name::text, d.json_value::text
           FROM ir_default d JOIN ir_model_fields f ON f.id = d.field_id
          WHERE d.user_id IS NULL AND d.condition IS NULL AND COALESCE(d.company_id, $1) = $1
          ORDER BY f.model, f.name, d.company_id NULLS LAST, d.id",
        &[&company],
    )?;
    Ok(rows
        .iter()
        .map(|r| ((r.get(0), r.get(1)), r.get(2)))
        .collect())
}

struct Read {
    moves: Vec<i32>,
    company: i32,
    products: Vec<i32>,
    partners: Vec<i32>,
    user: i32,
    defaults: Defaults,
}

impl Draft {
    /// Refuse what is given for a column that is not written here.
    fn can_store(&self, values: &Value, lines: &[Value]) -> Done<()> {
        let registry = self.invoices.store.registry();
        let all = std::iter::once((MOVE, values)).chain(lines.iter().map(|line| (LINE, line)));
        for (model, values) in all {
            for name in names(values)? {
                let field = registry.field(model, &name);
                let no_column =
                    field.is_some_and(|f| f.stored && NOT_READ.contains(&f.kind.as_str()));
                if no_column || (model == MOVE && NOT_WRITTEN.contains(&&*name)) {
                    return unsupported(format!("a value for {model}.{name}"));
                }
            }
        }
        Ok(())
    }

    /// The SQL of a field, when it is kept in a column or a table of its own.
    fn expression(&self, read: &Read, model: &str, name: &str, field: &Field) -> Option<String> {
        let columns = self.columns.get(&table_of(model))?;
        if let Some((relation, one, other)) = &field.relation {
            let comodel = table_of(&field.comodel);
            let order = self.invoices.store.registry().order(&field.comodel)?;
            let known = self.columns.get(&comodel)?;
            let order: Vec<String> = order
                .iter()
                .filter(|(f, _)| known.contains_key(f))
                .map(|(f, down)| format!("x.{f}{}", if *down { " DESC" } else { "" }))
                .collect();
            return Some(format!(
                "(SELECT COALESCE(json_agg(x.id ORDER BY {}), '[]') FROM {relation} r
                    JOIN {comodel} x ON x.id = r.{other} WHERE r.{one} = t.id)",
                order.join(", ")
            ));
        }
        let kind = columns.get(name)?;
        Some(if field.company_dependent {
            let key = (model.to_owned(), name.to_owned());
            let default = read
                .defaults
                .get(&key)
                .map_or("null", String::as_str)
                .replace('\'', "''");
            format!(
                "COALESCE(t.{name} -> '{}', '{default}'::jsonb)",
                read.company
            )
        } else if kind == "jsonb" && matches!(field.kind.as_str(), "char" | "text" | "html") {
            format!("t.{name} ->> 'en_US'")
        } else {
            format!("t.{name}")
        })
    }

    fn load(
        &mut self,
        tx: &mut Transaction<'_>,
        read: &Read,
        model: &'static str,
        condition: &str,
    ) -> Done<()> {
        let store = self.invoices.store.clone();
        let own: BTreeMap<&str, &str> = table_rows(ROWS)
            .filter(|line| {
                line[0] == model
                    && line[1] != "*"
                    && line[1] != "search"
                    && !line[1].starts_with("one2many ")
            })
            .map(|line| (line[1], line[2]))
            .collect();
        let fields: Vec<(&str, &Field, String, bool)> = store
            .registry()
            .fields(model)
            .filter(|(_, field)| !NOT_READ.contains(&field.kind.as_str()))
            .filter_map(|(name, field)| {
                let unknown = own.get(format!("{name}?").as_str());
                let sql = match own.get(name).or(unknown) {
                    Some(sql) => (*sql).to_owned(),
                    None if !field.stored || !field.related.is_empty() => return None,
                    None => self.expression(read, model, name, field)?,
                };
                Some((name, field, sql, unknown.is_some()))
            })
            .collect();
        let list: String = fields
            .iter()
            .map(|(name, _, sql, _)| format!(", ({sql}) AS \"{name}\""))
            .collect();
        // Every parameter has a use, whichever the condition names.
        let sql = format!(
            "SELECT row_to_json(q)::text FROM (SELECT t.id{list} FROM {} t
              WHERE ({condition}) AND $1::int[] IS NOT NULL AND $2::int IS NOT NULL AND $3::int[] IS NOT NULL
                AND $4::int[] IS NOT NULL AND $5::int IS NOT NULL
              ORDER BY t.id) q",
            table_of(model)
        );
        for row in tx.query(
            &sql,
            &[
                &read.moves,
                &read.company,
                &read.products,
                &read.partners,
                &read.user,
            ],
        )? {
            let row: Map<String, Json> = serde_json::from_str(row.get(0))
                .map_err(|e| EditError::Unsupported(format!("a row of {model}: {e}")))?;
            let id = row["id"].as_i64().unwrap_or_default();
            let mut values = BTreeMap::new();
            for (name, field, _, unknown) in &fields {
                if *unknown && row[*name].is_null() {
                    continue;
                }
                let value = decode(field, &row[*name])?;
                match &value {
                    Some(value) => store.load(model, id, name, value.clone()),
                    None => store.load_null(model, id, name),
                }
                values.insert((*name).to_owned(), value);
            }
            if [LINE, MOVE, PARTIAL, FULL].contains(&model) {
                self.before.insert((model, id), values);
            }
        }
        Ok(())
    }

    /// Note which companies have exceptions to their lock dates now.
    fn load_exceptions(&self, tx: &mut Transaction<'_>) -> Done<()> {
        let store = &self.invoices.store;
        for row in tx.query(
            "SELECT c.id, EXISTS (SELECT 1 FROM account_lock_exception e
                                   WHERE e.company_id = c.id AND COALESCE(e.active, FALSE)
                                     AND (e.end_datetime IS NULL OR e.end_datetime >= now() AT TIME ZONE 'UTC'))
               FROM res_company c",
            &[],
        )? {
            store.note(EXCEPTIONS, row.get::<_, i32>(0).into(), Value::Bool(row.get(1)));
        }
        Ok(())
    }

    /// Write what became different. The answer is the id `id` has in the
    /// database.
    fn write_back(&self, tx: &mut Transaction<'_>, context: Context, id: i64) -> Done<i64> {
        let store = &self.invoices.store;
        let (moves, now) = (store.ids(MOVE), store.ids(LINE));
        for model in [PARTIAL, FULL, LINE] {
            let there = store.ids(model);
            let read = self.before.keys().filter(|(m, _)| *m == model);
            let gone = read.map(|(_, id)| *id).filter(|id| !there.contains(id));
            let gone: Vec<i32> = gone.map(int).collect::<Done<_>>()?;
            if !gone.is_empty() {
                tx.execute(
                    &format!("DELETE FROM {} WHERE id = ANY($1)", table_of(model)),
                    &[&gone],
                )?;
            }
        }
        // Odoo took an id for every record it created, also for a line it
        // deleted again.
        let mut ids = BTreeMap::new();
        for new in self.new_from..store.next_id() {
            let model = store.model_of(new).unwrap_or_default();
            if ![MOVE, LINE, PARTIAL, FULL].contains(&&*model) {
                return unsupported(format!("a new {model}"));
            }
            let taken: i64 = tx
                .query_one(
                    "SELECT nextval(pg_get_serial_sequence($1, 'id'))",
                    &[&table_of(&model)],
                )?
                .get(0);
            ids.insert(new, taken);
        }
        let stored = |id: i64| ids.get(&id).copied().unwrap_or(id);
        let by_hand = store.noted(BY_HAND, id).is_some();
        let gaps = |tx: &mut Transaction<'_>, leaving: bool| -> Done<()> {
            od_posting::mark_gaps(tx, int(stored(id))?, leaving, by_hand).map_err(asked)
        };
        if let Some(renamed) = store.noted(LEAVING, id) {
            gaps(tx, true)?;
            // It still has its old number when it arrives in the journal, and
            // gives it up there.
            if renamed.truthy() {
                let journal = self.invoices.field(MOVE, id, "journal_id")?;
                let journal = match ops::attr(&self.invoices.ctx, &journal, "id")? {
                    Value::Int(journal) => int(journal)?,
                    _ => return unsupported("an invoice without a journal"),
                };
                tx.execute(
                    "UPDATE account_move SET journal_id = $2 WHERE id = $1",
                    &[&int(stored(id))?, &journal],
                )?;
                gaps(tx, false)?;
                gaps(tx, true)?;
            }
        }
        // What is referred to comes first.
        for (model, records) in [
            (
                FULL,
                store
                    .ids(FULL)
                    .into_iter()
                    .filter(|id| ids.contains_key(id))
                    .collect(),
            ),
            (MOVE, moves),
            (LINE, now),
            (PARTIAL, store.ids(PARTIAL)),
        ] {
            for record in records {
                self.store_row(tx, context, model, record, &ids)?;
            }
        }
        if store.noted(RENUMBERED, id).is_some() {
            gaps(tx, false)?;
        }
        let poster = od_posting::Context {
            today: context
                .today
                .to_string()
                .parse()
                .map_err(|_| EditError::Unsupported(format!("the day {}", context.today)))?,
            uid: context.user,
            can_review: true,
        };
        // Together what was posted together: numbers follow from that.
        let mut batches: BTreeMap<i64, (bool, Vec<i32>)> = BTreeMap::new();
        for id in store.ids(MOVE) {
            if let Some(Value::Tuple(batch)) = store.noted(POSTED, id) {
                if let [Value::Int(first), cancels] = &*batch {
                    let (_, ids) = batches
                        .entry(*first)
                        .or_insert((cancels.truthy(), Vec::new()));
                    ids.push(int(stored(id))?);
                }
            }
        }
        for (cancels, post) in batches.into_values() {
            let rules = &mut Rules(context, cancels);
            od_posting::post_within(tx, &poster, &post, rules).map_err(asked)?;
        }
        Ok(stored(id))
    }

    /// Insert or update one row and its many2many rows. `ids` are
    /// those that new records have in the database.
    fn store_row(
        &self,
        tx: &mut Transaction<'_>,
        context: Context,
        model: &'static str,
        id: i64,
        ids: &BTreeMap<i64, i64>,
    ) -> Done<()> {
        let there = |id: i64| ids.get(&id).copied().unwrap_or(id);
        let stored = there(id);
        let store = &self.invoices.store;
        let table = table_of(model);
        let columns = &self.columns[&table];
        let before = self.before.get(&(model, id));
        let mut row = Map::new();
        let mut relations = Vec::new();
        for (name, field) in store.registry().fields(model) {
            if !field.stored
                || NOT_READ.contains(&field.kind.as_str())
                || (field.relation.is_none() && !columns.contains_key(name))
                || matches!(name, "create_uid" | "write_uid")
            {
                continue;
            }
            // A field nobody gave a value stays without one.
            let nothing = !store.has(model, id, name)
                && field.compute.is_empty()
                && field.related.is_empty()
                && field.default.is_none();
            if before.is_none() && nothing {
                continue;
            }
            // Of a relation that was not read, nothing here changes.
            if before.is_some() && field.relation.is_some() && !store.has(model, id, name) {
                continue;
            }
            let value = self.invoices.field(model, id, name)?;
            let null = store
                .is_null(model, id, name)
                .unwrap_or_else(|| field.is_null(&value));
            let value = (!null).then_some(value);
            let old = before.and_then(|b| b.get(name));
            if old.is_some_and(|old| same(old.as_ref(), value.as_ref())) {
                continue;
            }
            if let Some(relation) = &field.relation {
                relations.push((relation, old.and_then(Option::as_ref), value));
                continue;
            }
            // What is related was not read; the database says what it was.
            let value = match &value {
                Some(value) => self.encode(model, id, field, value)?,
                None => Json::Null,
            };
            let value = match (&*field.kind, name, &value) {
                ("many2one", _, Json::Number(of)) => of.as_i64().map(there).into(),
                (_, "matching_number", Json::String(number)) => renumbered(number, there).into(),
                _ => value,
            };
            row.insert(name.to_owned(), value);
        }
        if before.is_some() && !row.is_empty() {
            let names: Vec<String> = row.keys().map(|name| format!("\"{name}\"")).collect();
            let list = names.join(", ");
            tx.execute(
                &format!(
                    "UPDATE {table} t SET ({list}, write_uid, write_date) =
                       (SELECT {list}, $3::int, now() AT TIME ZONE 'UTC' FROM jsonb_populate_record(t, $2::text::jsonb))
                      WHERE t.id = $1 AND to_jsonb(t) IS DISTINCT FROM to_jsonb(jsonb_populate_record(t, $2::text::jsonb))"
                ),
                &[&int(stored)?, &Json::Object(row).to_string(), &context.user],
            )?;
        } else if before.is_none() {
            row.insert("id".into(), stored.into());
            row.insert("create_uid".into(), context.user.into());
            row.insert("write_uid".into(), context.user.into());
            tx.execute(
                &format!(
                    "INSERT INTO {table} SELECT (jsonb_populate_record(NULL::{table},
                       $1::text::jsonb || jsonb_build_object('create_date', now() AT TIME ZONE 'UTC', 'write_date', now() AT TIME ZONE 'UTC'))).*"
                ),
                &[&Json::Object(row).to_string()],
            )?;
        }
        for (relation, old, value) in relations {
            relate(tx, relation, int(stored)?, old, value.as_ref())?;
        }
        Ok(())
    }

    /// A value as its column takes it.
    fn encode(&self, model: &str, id: i64, field: &Field, value: &Value) -> Done<Json> {
        let digits = match field.kind.as_str() {
            "monetary" => {
                let currency = self.invoices.field(model, id, &field.currency_field)?;
                match ops::attr(&self.invoices.ctx, &currency, "decimal_places")? {
                    Value::Int(digits) if currency.truthy() => Some(digits),
                    _ => None,
                }
            }
            _ => field.digits,
        };
        Ok(match (field.kind.as_str(), value) {
            ("float" | "monetary", Value::Float(x)) => match digits.map(usize::try_from) {
                Some(Ok(digits)) => format!("{x:.digits$}").into(),
                _ => json!(x),
            },
            ("boolean", Value::Bool(b)) => json!(b),
            (_, Value::Int(i)) => json!(i),
            (_, Value::Float(x)) => json!(x),
            (_, Value::Bool(b)) => json!(b),
            (_, Value::Str(s)) => json!(&**s),
            (_, Value::Date(d)) => json!(d.to_string()),
            ("many2one", Value::Records(r)) => r.ids.first().map_or(Json::Null, |id| json!(id)),
            ("json", value) => encode_json(value)?,
            (kind, value) => {
                return unsupported(format!("a '{}' in a column of {kind}", value.type_name()))
            }
        })
    }
}

/// A matching number names a reconcile, whole or, after `P`, partial.
fn renumbered(number: &str, there: impl Fn(i64) -> i64) -> String {
    let (partial, id) = number
        .strip_prefix('P')
        .map_or(("", number), |id| ("P", id));
    id.parse().map_or_else(
        |_| number.to_owned(),
        |id| format!("{partial}{}", there(id)),
    )
}

fn encode_json(value: &Value) -> Done<Json> {
    Ok(match value {
        Value::Dict(_) | Value::FrozenDict(_) => {
            let items: Vec<(Value, Value)> = value.with_dict(|d| {
                d.map
                    .iter()
                    .map(|(k, v)| (k.0.clone(), v.clone()))
                    .collect()
            });
            let mut out = Map::new();
            for (key, value) in items {
                let Value::Str(key) = key else {
                    return unsupported("a key in JSON that is no string");
                };
                out.insert(key.to_string(), encode_json(&value)?);
            }
            Json::Object(out)
        }
        Value::Int(i) => json!(i),
        Value::Float(x) => json!(x),
        Value::Str(s) => json!(&**s),
        Value::Bool(b) => json!(b),
        Value::None => Json::Null,
        other => return unsupported(format!("a '{}' in JSON", other.type_name())),
    })
}

fn int(id: i64) -> Done<i32> {
    i32::try_from(id).or_else(|_| unsupported(format!("the id {id}")))
}

/// NULL is only the same as NULL.
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.type_name() == b.type_name() && a.py_eq(b),
        (a, b) => a.is_none() && b.is_none(),
    }
}

/// Make the rows of a many2many those of `value`.
fn relate(
    tx: &mut Transaction<'_>,
    (table, one, other): &(String, String, String),
    id: i32,
    old: Option<&Value>,
    value: Option<&Value>,
) -> Done<()> {
    let ids = |value: Option<&Value>| -> Done<BTreeSet<i32>> {
        match value {
            Some(Value::Records(r)) => r.ids.iter().map(|id| int(*id)).collect(),
            _ => Ok(BTreeSet::new()),
        }
    };
    let (old, new) = (ids(old)?, ids(value)?);
    let gone: Vec<i32> = old.difference(&new).copied().collect();
    let added: Vec<i32> = new.difference(&old).copied().collect();
    if !gone.is_empty() {
        tx.execute(
            &format!("DELETE FROM {table} WHERE {one} = $1 AND {other} = ANY($2)"),
            &[&id, &gone],
        )?;
    }
    if !added.is_empty() {
        tx.execute(
            &format!("INSERT INTO {table} ({one}, {other}) SELECT $1, unnest($2::int[])"),
            &[&id, &added],
        )?;
    }
    Ok(())
}

/// A column's value as Odoo keeps it, `None` for NULL.
fn decode(field: &Field, value: &Json) -> R<Option<Value>> {
    if value.is_null() {
        return Ok(None);
    }
    let env = || Rc::new(Env::default());
    let refused = || Exc::not_lowered(format!("{value} in the {} {}", field.kind, field.name));
    Ok(Some(match (field.kind.as_str(), value) {
        ("many2one", id) => Value::records(
            &field.comodel,
            id.as_i64().filter(|id| *id != 0).into_iter().collect(),
            env(),
        ),
        ("many2many", Json::Array(ids)) => {
            let ids = ids
                .iter()
                .map(|id| id.as_i64().ok_or_else(refused))
                .collect::<R<_>>()?;
            Value::records(&field.comodel, ids, env())
        }
        ("float" | "monetary", x) => Value::Float(x.as_f64().ok_or_else(refused)?),
        ("integer", x) => Value::Int(x.as_i64().ok_or_else(refused)?),
        (_, Json::Bool(b)) => Value::Bool(*b),
        ("date", Json::String(s)) => Value::Date(Date::parse(s)?),
        ("json", x) => decode_json(x),
        (_, Json::String(s)) => Value::str(s.as_str()),
        _ => return Err(refused()),
    }))
}

/// JSON as a Python value.
pub fn decode_json(value: &Json) -> Value {
    match value {
        Json::Null => Value::None,
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => n
            .as_i64()
            .map_or_else(|| Value::Float(n.as_f64().unwrap_or(f64::NAN)), Value::Int),
        Json::String(s) => Value::str(s.as_str()),
        Json::Array(items) => Value::list(items.iter().map(decode_json).collect()),
        Json::Object(items) => {
            let mut dict = Dict::default();
            for (key, value) in items {
                // A string can always be a key.
                let _ = dict.insert(Value::str(key.as_str()), decode_json(value));
            }
            Value::dict(dict)
        }
    }
}
