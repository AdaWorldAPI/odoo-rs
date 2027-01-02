//! Odoo's own methods on Odoo's own database.
//!
//! What a user does with a move from its form is an [`Action`]: a draft, a
//! change, posting it, a reversal. Everything that follows from one is Odoo's
//! code, compiled into `od_generated`: its `create` and `write`, the taxes,
//! `_post`, the numbers, the hashes, `reconcile`. What that code asks of the
//! world besides records is answered in `host.rs`.
//!
//! [`perform`] does an action in a transaction. The transaction is the
//! caller's. Odoo works in one that is `REPEATABLE READ`, and so must whoever
//! shares a database with it. After an error it must be rolled back. Who may do
//! what is the caller's to check.

pub mod behaviour;
pub mod body;
pub mod buttons;
mod files;
pub mod form;
mod guard;
mod host;
mod i18n;
pub mod lines;
mod locale;
mod mail;
pub mod menus;
pub mod note;
pub mod periods;
pub mod print;
pub mod question;
mod qweb;
pub mod read;
pub mod said;
mod server;
pub mod spog;
mod tables;
pub mod transcript;
pub mod warm;
pub mod when;
pub mod wizard;

use std::collections::BTreeSet;
use std::fmt;
use std::rc::Rc;
use std::sync::Arc;

use od_orm::database::{decode_json, Cell, Database, Failure};
use od_orm::{Field, Registry, Setup, Store};
use postgres::Transaction;
use ruff_python_polyfill::{ops, Args, Ctx, Date, Dict, Env, Exc, Value, R};
use serde_json::Value as Json;

pub use server::with_stack;

const MOVE: &str = "account.move";
const LINE: &str = "account.move.line";
const PARTIAL: &str = "account.partial.reconcile";
const FULL: &str = "account.full.reconcile";
/// The wizard that reverses moves. Its records are not kept.
const REVERSAL: &str = "account.move.reversal";
const PAYMENT: &str = "account.payment";
const PARTNER: &str = "res.partner";
const PRODUCT: &str = "product.template";
/// The wizard that pays invoices. Its records are not kept.
const REGISTER: &str = "account.payment.register";
/// The wizard that sends an invoice. Its records are not kept.
const SENDING: &str = "account.move.send.wizard";
/// A transaction of a bank account, which adds to a move.
const TRANSACTION: &str = "account.bank.statement.line";
const STATEMENT: &str = "account.bank.statement";

/// The fields of the models in use, as Odoo's registry has them.
const FIELDS: &str = include_str!("../../../harvest/registry/fields.tsv");
/// And the order of their records.
const MODELS: &str = include_str!("../../../harvest/registry/models.tsv");
/// And what is checked after which field changed.
const CHECKS: &str = include_str!("../../../harvest/registry/constraints.tsv");
/// And what is checked before a deletion.
const DELETIONS: &str = include_str!("../../../harvest/registry/ondelete.tsv");
/// What a change makes due, in Odoo's order.
const TRIGGERS: &str = include_str!("../../../harvest/registry/triggers.tsv");
/// And how all of these differ with Peppol, as `diff -U0` says it.
const PEPPOL: &str = include_str!("../../../harvest/registry/account_peppol.diff");
/// And with the layout of a German or Swiss document.
const DIN5008: &str = include_str!("../../../harvest/registry/l10n_din5008.diff");
/// And with the checks of VAT numbers, which most countries have.
const VAT: &str = include_str!("../../../harvest/registry/base_vat.diff");
/// And in Belgium, where those are too.
const BELGIUM: &str = include_str!("../../../harvest/registry/l10n_be.diff");
/// The same again, to the tables with Peppol.
const DIN5008_WITH_PEPPOL: &str =
    include_str!("../../../harvest/registry/l10n_din5008.account_peppol.diff");
const VAT_WITH_PEPPOL: &str =
    include_str!("../../../harvest/registry/base_vat.account_peppol.diff");
const BELGIUM_WITH_PEPPOL: &str =
    include_str!("../../../harvest/registry/l10n_be.account_peppol.diff");

/// Odoo's registry of the models in use, without the addons that Odoo installs
/// in some countries only.
pub fn registry() -> Result<Registry, String> {
    Registry::parse(FIELDS, MODELS, CHECKS, DELETIONS)
}

/// What is given to a record, by field.
pub type Given = Vec<(String, Json)>;

/// A command on an invoice line, as it is given.
#[derive(Debug, Clone)]
pub enum Line {
    Create(Given),
    Update(i32, Given),
    Delete(i32),
}

/// A button on a payment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Post,
    Draft,
    Validate,
    Reject,
    Cancel,
    Unlink,
}

/// What a bank says: one transaction, or a statement of several.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bank {
    Transaction,
    Statement,
}

impl Bank {
    fn model(self) -> &'static str {
        match self {
            Self::Transaction => TRANSACTION,
            Self::Statement => STATEMENT,
        }
    }
}

/// What a user does with moves, payments and bank statements.
#[derive(Debug, Clone)]
pub enum Action {
    /// `account.move.create`: a draft of a company, with its invoice lines.
    Create {
        company: i32,
        values: Given,
        lines: Vec<Given>,
    },
    /// `account.move.write`.
    Write {
        id: i32,
        values: Given,
        lines: Vec<Line>,
    },
    /// `action_post`: all of them or none.
    Post(Vec<i32>),
    /// `button_draft`.
    Reset(Vec<i32>),
    /// `button_cancel`.
    Cancel(Vec<i32>),
    Unlink(Vec<i32>),
    /// A button of the form of a move, by the method that it calls, with the
    /// context that the form gives it ([`buttons`]). It must have the button. An
    /// `answer` is for the window that it opens ([`question`], [`wizard`]).
    Button {
        /// The model of the form.
        on: &'static str,
        id: i32,
        name: String,
        answer: Option<buttons::Answer>,
    },
    /// `account.move.line.reconcile`, of journal items with each other.
    Reconcile(Vec<i32>),
    /// `account.move.line.remove_move_reconcile`.
    Unreconcile(Vec<i32>),
    /// What the form of a move does with one of its payments, or with one that it offers
    /// ([`lines::can_match`]).
    Match {
        id: i32,
        what: lines::Match,
    },
    /// The wizard for credit notes. With `anew` each move is also created once
    /// more, to be changed.
    Reverse {
        ids: Vec<i32>,
        values: Given,
        anew: bool,
    },
    /// The wizard that pays moves.
    Pay {
        ids: Vec<i32>,
        values: Given,
    },
    /// The wizard that makes the PDF of an invoice, and the mail that it goes with. The
    /// mail stays in Odoo's queue.
    Send {
        id: i32,
        values: Given,
    },
    /// The form of a move, a payment, a contact or a product is filled in, and written at
    /// the end: that of a new one of the company, or of the one with this id ([`form`]).
    Form {
        model: &'static str,
        ids: Vec<i32>,
        company: i32,
        /// What the client has in the context, as `default_move_type` of a move.
        context: Json,
        fills: form::Fills,
    },
    /// `account.payment.create`: a payment of a company, of no invoice.
    CreatePayment {
        company: i32,
        values: Given,
    },
    /// `account.payment.write`.
    WritePayment {
        id: i32,
        values: Given,
    },
    Payment(Press, Vec<i32>),
    /// `create` of a transaction, which is posted at once, or of a statement.
    CreateBank {
        of: Bank,
        company: i32,
        values: Given,
    },
    WriteBank {
        of: Bank,
        id: i32,
        values: Given,
    },
    UnlinkBank(Bank, Vec<i32>),
    /// `account.bank.statement.line.action_undo_reconciliation`.
    UndoReconciliation(Vec<i32>),
}

/// Asks a server for a page: its status and its text, or why there is none.
pub type Ask = fn(url: &str) -> Result<(u16, String), String>;

/// What becomes of what Odoo asks another server.
#[derive(Debug, Clone, Copy, Default)]
pub enum Servers {
    /// Such a question is an error that names the server. Whether a contact is in the
    /// Peppol network is not asked, and it stays unchecked.
    #[default]
    Unasked,
    /// The answer is that of Odoo where there is no network.
    Unreachable,
    /// As `Unasked`, but Odoo's Peppol server is asked about a contact this way: it is
    /// told the number of the contact.
    Peppol(Ask),
}

/// Who acts, and when.
#[derive(Debug, Clone, Copy)]
pub struct Context {
    pub user: i32,
    /// The current day where the user is.
    pub today: Date,
    /// Python 3.x adds and rounds as this one does.
    pub python_minor: u8,
    /// Where Odoo keeps the files of this database, when they may be read.
    pub filestore: Option<&'static std::path::Path>,
    /// What becomes of what Odoo asks another server.
    pub servers: Servers,
    /// The hot tier that is asked before the database, for what is only read. It is
    /// the caller's to begin it with the transaction.
    pub near: Option<&'static Near>,
    /// Whether somebody sends what Odoo puts into its queues, by mail or by post. Where
    /// nobody does, the window that sends an invoice offers neither.
    pub sends: bool,
    /// What is kept of the modules, models, fields and rights between sessions.
    pub kept: Option<&'static Kept>,
}

/// Why nothing was done.
#[derive(Debug)]
pub enum ActionError {
    /// Odoo raises this too.
    Refused(Exc),
    /// Odoo does something here that is not here.
    Unsupported(String),
}

impl fmt::Display for ActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(e) => write!(f, "refused: {e}"),
            Self::Unsupported(what) => write!(f, "unsupported: {what}"),
        }
    }
}

impl std::error::Error for ActionError {}

impl From<Exc> for ActionError {
    fn from(e: Exc) -> Self {
        // Any other exception is a fault here, not Odoo's answer: of all values
        // that are wrong, it says so of the one that a field does not take.
        let is_answer = match &*e.kind {
            "ZeroDivisionError" => true,
            "ValueError" => e.message.starts_with("Wrong value for "),
            kind => kind.starts_with("odoo.exceptions."),
        };
        if is_answer {
            Self::Refused(e)
        } else {
            Self::Unsupported(e.to_string())
        }
    }
}

impl From<Failure> for ActionError {
    fn from(e: Failure) -> Self {
        Self::from(Exc::from(e))
    }
}

type Done<T> = Result<T, ActionError>;

/// An error, on its way out of the thread of the records.
enum Raised {
    Exception(String, String, Vec<&'static str>),
    Unsupported(String),
}

impl From<ActionError> for Raised {
    fn from(e: ActionError) -> Self {
        match e {
            ActionError::Refused(e) => Self::Exception(e.kind.to_string(), e.message, e.trace),
            ActionError::Unsupported(what) => Self::Unsupported(what),
        }
    }
}

impl From<Raised> for ActionError {
    fn from(raised: Raised) -> Self {
        match raised {
            Raised::Exception(kind, message, trace) => {
                let mut e = Exc::new(&kind, message);
                e.trace = trace;
                Self::Refused(e)
            }
            Raised::Unsupported(what) => Self::Unsupported(what),
        }
    }
}

/// Do an action in a transaction, and write what it changed. The answer is the
/// ids of the moves it made, or of those it was done to.
pub fn perform(tx: &mut Transaction<'_>, context: Context, action: &Action) -> Done<Vec<i32>> {
    observe(tx, context, action, |_, _| {})
}

/// The same, while `watch` sees every statement with its answer.
pub fn observe(
    tx: &mut Transaction<'_>,
    context: Context,
    action: &Action,
    watch: impl FnMut(&str, &Result<od_orm::database::Rows, Failure>),
) -> Done<Vec<i32>> {
    observe_near(tx, context, None, action, watch)
}

pub use od_lanes::{Hot, Kept};

/// The tables in the lanes, for the sessions of a process.
pub type Near = std::sync::Arc<std::sync::Mutex<Hot>>;

/// The same with the hot tier `near` in front of the database: of rows that
/// nobody wrote it answers ([`od_lanes::Hot`]). It is the caller's to begin it
/// with the transaction, and to say when that ends and when it is committed.
pub fn observe_near(
    tx: &mut Transaction<'_>,
    context: Context,
    near: Option<&Near>,
    action: &Action,
    watch: impl FnMut(&str, &Result<od_orm::database::Rows, Failure>),
) -> Done<Vec<i32>> {
    did(tx, context, near, action, watch).map(|did| did.ids)
}

/// The same, with what Odoo's client opens then.
fn perform_and(
    tx: &mut Transaction<'_>,
    context: Context,
    action: &Action,
) -> Done<Option<buttons::Window>> {
    did(tx, context, None, action, |_, _| {}).map(|did| did.window)
}

fn did(
    tx: &mut Transaction<'_>,
    context: Context,
    near: Option<&Near>,
    action: &Action,
    watch: impl FnMut(&str, &Result<od_orm::database::Rows, Failure>),
) -> Done<Did> {
    let near = near.or(context.near).cloned();
    let program =
        |database| done(&tiers(near, context, database).0, context, action).map_err(Raised::from);
    let did = server::serve(tx, context.filestore, program, watch);
    let did = did.map_err(|e| ActionError::Unsupported(format!("no thread: {e}")))?;
    did.map_err(ActionError::from)
}

/// What an action came to.
struct Did {
    ids: Vec<i32>,
    /// What is to be looked at of a form before it is written.
    page: Option<(form::Page, Vec<form::Problem>)>,
    /// What Odoo's client opens after a button.
    window: Option<buttons::Window>,
}

/// The tiers in front of the database, and the one that knows what is kept.
fn tiers(
    near: Option<Near>,
    context: Context,
    database: Rc<dyn Database>,
) -> (Rc<dyn Database>, Option<Rc<od_lanes::Keeps>>) {
    let keeps = context
        .kept
        .map(|kept| Rc::new(od_lanes::Keeps::new(kept, Rc::clone(&database))));
    let database = match &keeps {
        Some(keeps) => Rc::<od_lanes::Keeps>::clone(keeps),
        None => database,
    };
    let database = match near {
        Some(near) => Rc::new(od_lanes::Tiers::new(near, database)),
        None => database,
    };
    (database, keeps)
}

/// Where a form for a new move is open.
#[derive(Debug, serde::Deserialize)]
pub struct On {
    pub company: i32,
    pub context: serde_json::Map<String, Json>,
}

/// What the method `name` of the moves `ids` gives, called with these keywords,
/// as Python's `repr` shows it. What it changed is written, for the caller to look
/// at and to roll back: who may call what is not asked here. On no move it is
/// called in the company and with the context of `on`; so is one of another model,
/// as `ir.actions.report._render_qweb_html`.
pub fn ask(
    tx: &mut Transaction<'_>,
    context: Context,
    ids: &[i32],
    name: &str,
    keywords: &serde_json::Map<String, Json>,
    on: Option<&On>,
) -> Done<String> {
    let (model, name) = name.rsplit_once('.').unwrap_or((MOVE, name));
    let known = |m: &&ruff_python_polyfill::Method| m.model == model && m.name == name;
    let method = od_generated::METHODS.iter().find(known);
    let method = method.ok_or_else(|| ActionError::Unsupported(format!("no method {name}")))?;
    // The records of another model are no moves.
    let moves = if model == MOVE { ids } else { &[] };
    within(
        tx,
        context,
        on.map(|on| on.company),
        ids,
        |session, check| {
            check(moves)?;
            let mut args = Args::new();
            for (name, value) in keywords {
                args = args.kw(name, session.argument(value)?);
            }
            let mut moves = session.records(model, ids);
            if let Some(on) = on {
                let mut more = on.context.iter();
                let more = more.try_fold(Args::new(), |args, (name, value)| {
                    R::Ok(args.kw(name, session.argument(value)?))
                })?;
                moves = session.call(&moves, "with_context", more)?;
            }
            let given = session.call(&moves, method.name, args)?;
            // Before anything is written, as whoever asked would see it.
            let shown = ruff_python_polyfill::format::repr(&given);
            session.end()?;
            Ok(shown)
        },
    )
}

/// Run `program` in a session of the company, or of that of the moves `of`. It is
/// also given what refuses moves with something that is not here. That says what
/// they have, so it is for those only that the user may see.
fn within<T: Send>(
    tx: &mut Transaction<'_>,
    context: Context,
    company: Option<i32>,
    of: &[i32],
    program: impl FnOnce(&Session, &dyn Fn(&[i32]) -> Done<()>) -> Done<T> + Send,
) -> Done<T> {
    let near = context.near.cloned();
    let program = |database: Rc<dyn Database>| {
        let (database, keeps) = tiers(near, context, database);
        let company = match company {
            Some(company) => company,
            None => company_of(&*database, context.user, &Action::Post(of.to_vec()))?,
        };
        let installed = guard::installed(&*database)?;
        guard::addons(&installed)?;
        let check = |moves: &[i32]| guard::check(&*database, &installed, company, MOVE, moves);
        // What the company has, before anything is done in it.
        check(&[])?;
        let of = match &keeps {
            Some(keeps) if warm::is_one_that_stays() => keeps.signals()?,
            _ => None,
        };
        let of = of.map(|said| warm::Of::new(context, company, &installed, said));
        host::ask_by(context.servers);
        let session = match of.as_ref().and_then(|of| warm::take(of, &database)) {
            Some(session) => session,
            None => Session::new(context, company, &installed, &database)?,
        };
        let why = guard::documents(&*database, &installed, company)?;
        let why = why.map_or(Value::None, Value::str);
        session.store.note(qweb::ASKED, 0, why);
        let done = program(&session, &check)?;
        if let (Some(of), Some(keeps)) = (of, keeps) {
            if !keeps.changed() {
                warm::keep(of, session);
            }
        }
        Ok(done)
    };
    let program = |database| program(database).map_err(|e: ActionError| Raised::from(e));
    let done = if warm::is_one_that_stays() {
        server::serve_here(tx, context.filestore, program)
    } else {
        server::serve(tx, context.filestore, program, |_, _| {})
    };
    let done = done.map_err(|e| ActionError::Unsupported(format!("no thread: {e}")))?;
    done.map_err(ActionError::from)
}

/// Do an action on a database that is asked here. Compiled methods call each
/// other deeply: this needs the stack of [`with_stack`].
pub fn run(database: &Rc<dyn Database>, context: Context, action: &Action) -> Done<Vec<i32>> {
    done(database, context, action).map(|did| did.ids)
}

fn done(database: &Rc<dyn Database>, context: Context, action: &Action) -> Done<Did> {
    let company = match action {
        // A contact or a product can be of no company.
        Action::Form {
            model,
            company,
            ids,
            ..
        } if ids.is_empty() || ![MOVE, PAYMENT].contains(model) => *company,
        Action::Create { company, .. }
        | Action::CreatePayment { company, .. }
        | Action::CreateBank { company, .. } => *company,
        _ => company_of(&**database, context.user, action)?,
    };
    let (model, ids) = action.records();
    let installed = guard::installed(&**database)?;
    guard::addons(&installed)?;
    guard::check(&**database, &installed, company, model, ids)?;
    if matches!(action, Action::Form { .. }) {
        match model {
            PARTNER => guard::contacts(&installed)?,
            PRODUCT => guard::products(&installed)?,
            _ => {}
        }
    }
    let session = Session::new(context, company, &installed, database)?;
    if action.renders() {
        // Only this makes a document, so only this has to have the templates that are known.
        let why = guard::documents(&**database, &installed, company)?;
        session
            .store
            .note(qweb::ASKED, 0, why.map_or(Value::None, Value::str));
    }
    let done = session.act(action)?;
    session.end()?;
    // What was changed or made may now be what is not here.
    for model in [MOVE, PAYMENT] {
        let made = session.store.made(model).into_iter();
        let mut after: Vec<i32> = made.filter_map(|id| i32::try_from(id).ok()).collect();
        match action {
            Action::Write { id, .. } if model == MOVE => after.push(*id),
            Action::Form { model: of, ids, .. } if model == *of => after.extend(ids),
            Action::WritePayment { id, .. } if model == PAYMENT => after.push(*id),
            _ => {}
        }
        if !after.is_empty() {
            guard::check(&**database, &installed, company, model, &after)?;
        }
    }
    Ok(done)
}

impl Action {
    /// What it does, `ON :: DO`. None for the wizards and for what a bank says,
    /// whose models have no class.
    #[must_use]
    pub fn behaviour(&self) -> Option<u32> {
        use behaviour::at;
        Some(match self {
            Self::Create { .. } => at::MOVE_CREATE,
            Self::Write { .. } => at::MOVE_WRITE,
            Self::Form { model, ids, .. } => return form::address(model, ids.is_empty()),
            Self::Post(_) => at::MOVE_POST,
            Self::Reset(_) => at::MOVE_DRAFT,
            Self::Cancel(_) => at::MOVE_CANCEL,
            Self::Unlink(_) => at::MOVE_UNLINK,
            Self::Button { on, name, .. } => return behaviour::address(on, name),
            Self::Reconcile(_) => at::LINE_RECONCILE,
            Self::Unreconcile(_) => at::LINE_UNRECONCILE,
            Self::Match { what, .. } => match what {
                lines::Match::Add(_) => at::MOVE_ASSIGN,
                lines::Match::Undo(_) => at::MOVE_REMOVE,
            },
            Self::CreatePayment { .. } => at::PAYMENT_CREATE,
            Self::WritePayment { .. } => at::PAYMENT_WRITE,
            Self::Payment(press, _) => match press {
                Press::Post => at::PAYMENT_POST,
                Press::Draft => at::PAYMENT_DRAFT,
                Press::Validate => at::PAYMENT_VALIDATE,
                Press::Reject => at::PAYMENT_REJECT,
                Press::Cancel => at::PAYMENT_CANCEL,
                Press::Unlink => at::PAYMENT_UNLINK,
            },
            Self::Reverse { .. }
            | Self::Pay { .. }
            | Self::Send { .. }
            | Self::CreateBank { .. }
            | Self::WriteBank { .. }
            | Self::UnlinkBank(..)
            | Self::UndoReconciliation(_) => return None,
        })
    }

    /// Whether it makes the document of a move.
    fn renders(&self) -> bool {
        match self {
            Self::Send { .. } => true,
            // Somebody else than who makes a move is told that it is theirs.
            Self::Form { .. } => true,
            Self::Button { on, name, .. } => *on == MOVE && name == buttons::SEND,
            _ => false,
        }
    }

    /// The model and the ids of the records it is done to.
    fn records(&self) -> (&'static str, &[i32]) {
        match self {
            Self::Create { .. } => (MOVE, &[]),
            Self::Button { on, id, .. } => (on, std::slice::from_ref(id)),
            Self::Write { id, .. } | Self::Send { id, .. } | Self::Match { id, .. } => {
                (MOVE, std::slice::from_ref(id))
            }
            Self::Post(ids)
            | Self::Reset(ids)
            | Self::Cancel(ids)
            | Self::Unlink(ids)
            | Self::Reverse { ids, .. }
            | Self::Pay { ids, .. } => (MOVE, ids),
            Self::Form { model, ids, .. } => (model, ids),
            Self::CreatePayment { .. } => (PAYMENT, &[]),
            Self::WritePayment { id, .. } => (PAYMENT, std::slice::from_ref(id)),
            Self::Payment(_, ids) => (PAYMENT, ids),
            Self::Reconcile(ids) | Self::Unreconcile(ids) => (LINE, ids),
            Self::CreateBank { of, .. } => (of.model(), &[]),
            Self::WriteBank { of, id, .. } => (of.model(), std::slice::from_ref(id)),
            Self::UnlinkBank(of, ids) => (of.model(), ids),
            Self::UndoReconciliation(ids) => (TRANSACTION, ids),
        }
    }
}

/// Ids as an array in SQL.
fn array(ids: &[i32]) -> String {
    let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
    format!("'{{{}}}'::int[]", ids.join(","))
}

/// The company of the records, which is the active one while they are changed.
fn company_of(database: &dyn Database, user: i32, action: &Action) -> Done<i32> {
    let (model, ids) = action.records();
    let sql = format!(
        "SELECT DISTINCT company_id FROM {} WHERE id = ANY({})",
        model.replace('.', "_"),
        array(ids)
    );
    let rows = database.query(&sql)?;
    if rows.rows.len() > 1 {
        let what = format!("records of {model} of several companies");
        return Err(ActionError::Unsupported(what));
    }
    let company = |row: &Vec<Cell>| match row.first() {
        Some(Cell::Int(id)) => i32::try_from(*id).ok(),
        _ => None,
    };
    let mut found = rows.rows.first().and_then(company);
    // A statement without transactions has no journal and so no company: the
    // records are there, and who acts has a company.
    if found.is_none() && !rows.rows.is_empty() {
        let sql = format!("SELECT company_id FROM res_users WHERE id = {user}");
        found = database.query(&sql)?.rows.first().and_then(company);
    }
    found.ok_or_else(|| {
        let e = Exc::new("odoo.exceptions.MissingError", format!("{model}{ids:?}"));
        ActionError::from(e)
    })
}

/// What a field that somebody added may say that is not asked for here.
const NOT_READ: [&str; 17] = [
    "domain",
    "group_expand",
    "help",
    "index",
    "manual",
    "required",
    "sanitize",
    "sanitize_attributes",
    "sanitize_form",
    "sanitize_overridable",
    "sanitize_style",
    "sanitize_tags",
    "selection",
    "size",
    "strip_classes",
    "strip_style",
    "depends",
];

/// What is known of such a field besides: whether each language has a text of its own, as
/// a whole or, where a function says how, by its terms.
fn told_of(translated: &str) -> serde_json::Map<String, serde_json::Value> {
    let mut not_read = NOT_READ.to_vec();
    let mut own = serde_json::Map::new();
    match translated {
        "" => {}
        "standard" => {
            own.insert("translate".to_owned(), true.into());
        }
        _ => not_read.push("translate"),
    }
    own.insert("?".to_owned(), serde_json::json!(not_read));
    own
}

/// Odoo's class for the fields of a type, which Odoo's own fields have too.
fn class_of(kind: &str) -> String {
    let mut lines = FIELDS.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let at = |name| columns.iter().position(|c| *c == name);
    let (Some(of_kind), Some(of_class)) = (at("type"), at("class")) else {
        return String::new();
    };
    let class = lines.find_map(|line| {
        let cells: Vec<&str> = line.split('\t').collect();
        // A picture is of the type of other files.
        let is_it = cells.get(of_kind) == Some(&kind) && !cells[of_class].ends_with(".Image");
        is_it.then(|| format!("odoo.orm.{}", cells[of_class]))
    });
    class.unwrap_or_default()
}

/// The fields that somebody added to this database, such as one for each plan
/// of analytic accounts.
fn own_fields(database: &dyn Database) -> Done<Vec<(String, Field)>> {
    let sql = "SELECT model::text, name::text, ttype::text, COALESCE(relation, '')::text, COALESCE(on_delete, '')::text,
                      COALESCE(store, false), COALESCE(copied, false), COALESCE(readonly, false),
                      COALESCE(compute, '') <> '' OR COALESCE(related, '') <> ''
                        OR ttype IN ('one2many', 'many2many') OR COALESCE(company_dependent, false),
                      COALESCE(currency_field, CASE WHEN ttype = 'monetary' THEN (
                        SELECT c.name FROM ir_model_fields c WHERE c.model = f.model AND c.name IN ('currency_id', 'x_currency_id')
                         ORDER BY c.name LIMIT 1) END, '')::text,
                      COALESCE(translate, '')::text
                 FROM ir_model_fields f WHERE state = 'manual' ORDER BY model, name";
    let mut own = Vec::new();
    for row in database.query(sql)?.rows {
        let [Cell::Text(model), Cell::Text(name), Cell::Text(kind), Cell::Text(comodel), Cell::Text(ondelete), Cell::Bool(stored), Cell::Bool(copied), Cell::Bool(readonly), Cell::Bool(by_a_rule), Cell::Text(currency_field), Cell::Text(translated)] =
            &row[..]
        else {
            return Err(ActionError::Unsupported(format!("the field {row:?}")));
        };
        let is_known = || FIELDS.lines().any(|l| l.split('\t').next() == Some(model));
        if *by_a_rule {
            if *stored && is_known() {
                let what =
                    format!("the field {model}.{name}, which follows a rule of this database");
                return Err(ActionError::Unsupported(what));
            }
            // What asks for it is told that it is not known.
            continue;
        }
        let field = Field {
            name: name.clone(),
            kind: kind.clone(),
            comodel: comodel.clone(),
            ondelete: ondelete.clone(),
            currency_field: currency_field.clone(),
            stored: *stored,
            copied: *copied,
            readonly: *readonly,
            class: class_of(kind),
            own: told_of(translated),
            ..Field::default()
        };
        own.push((model.clone(), field));
    }
    Ok(own)
}

fn command(what: i64, line: i64, values: Option<Value>) -> Value {
    let parts = [Value::Int(what), Value::Int(line)];
    Value::tuple(parts.into_iter().chain(values).collect())
}

/// What Odoo's cleaning leaves of a text with markup: a note that was rendered
/// here stays as it is, and of a message of the chatter it is what
/// [`said::cleaned`], [`body::of_message`] or [`body::of_assignment`] knows.
fn kept(model: &str, field: &str, text: &str) -> Option<String> {
    if note::is_rendered(text) {
        return Some(text.to_owned());
    }
    match (model, field) {
        (REGISTER, "installments_switch_html") => said::cleaned(text),
        ("mail.message", "body") => said::cleaned(text)
            .or_else(|| body::of_message(text))
            .or_else(|| body::of_assignment(text)),
        (SENDING, "body") => body::cleaned(text),
        _ => None,
    }
}

/// Records of the database, for one piece of work.
struct Session {
    store: Store,
    ctx: Ctx,
    /// As [`Context::sends`].
    sends: bool,
}

impl Session {
    fn new(
        context: Context,
        company: i32,
        installed: &BTreeSet<String>,
        database: &Rc<dyn Database>,
    ) -> Done<Self> {
        let mut quiet = Dict::default();
        let companies = Value::list(vec![Value::Int(company.into())]);
        quiet.insert(Value::str("allowed_company_ids"), companies)?;
        let tables = tables::of(installed).map_err(ActionError::Unsupported)?;
        let mut registry = tables.registry();
        let own = own_fields(&**database)?;
        if !own.is_empty() {
            Arc::make_mut(&mut registry).extend(own);
        }
        let store = Store::new(Setup {
            registry,
            triggers: Some(&tables.triggers),
            company: company.into(),
            user: context.user.into(),
            today: Some(context.today),
            context: quiet,
            answers: host::answers(),
            functions: host::functions(context.servers),
            texts: Some(i18n::text),
            clean: Some(kept),
            database: Some(Rc::clone(database)),
            ..Setup::default()
        });
        let ctx = Ctx::new(store.host(), od_generated::METHODS, context.python_minor)
            .with_classes(od_generated::CLASSES)
            .with_names(od_generated::NAMES);
        // The language of the user and the time zone, as a session of Odoo has them.
        let users = Value::records("res.users", Vec::new(), store.env());
        match ops::call_method(&ctx, &users, "context_get", Args::new())? {
            Value::FrozenDict(of_user) => store.know_user(&of_user)?,
            Value::Dict(of_user) => store.know_user(&of_user.borrow())?,
            other => return Err(Exc::type_error(format!("context_get() gave {other:?}")).into()),
        }
        Ok(Self {
            store,
            ctx,
            sends: context.sends,
        })
    }

    /// The values of an action as Odoo's methods take them. A document is the
    /// HTML that Odoo keeps of it, which the store takes as it is.
    fn dict(&self, given: &Given) -> R<Dict> {
        let mut out = Dict::default();
        for (name, value) in given {
            let value = if note::is_document(value) {
                let html = note::html(value)
                    .map_err(|why| Exc::not_lowered(format!("{why}, for {name}")))?;
                Value::str(html.as_str())
            } else {
                decode_json(value)
            };
            out.insert(Value::str(name.as_str()), value)?;
        }
        Ok(out)
    }

    /// Everything is computed and written, and the ranks of partners rise.
    fn end(&self) -> R<()> {
        // Odoo adds to a rank as a superuser, and the partner is then written by
        // the user like any other record.
        let env = self.store.env();
        let sudo = Rc::new(Env {
            su: true,
            ..(*env).clone()
        });
        for rank in host::RANKS {
            for (partner, more) in self.store.notes_of(rank) {
                let partner = Value::records("res.partner", vec![partner], Rc::clone(&sudo));
                let known = ops::attr(&self.ctx, &partner, rank)?;
                let risen = ops::binary(ops::Op::Add, &known, &more)?;
                ops::setattr(&self.ctx, &partner, rank, risen)?;
            }
        }
        self.store.commit(&self.ctx, &env)
    }

    fn act(&self, action: &Action) -> R<Did> {
        if let Action::Form {
            model,
            ids,
            context,
            fills,
            ..
        } = action
        {
            return match form::fill(self, model, ids.first().copied(), context, fills)? {
                form::Came::Written(id) => Ok(Did {
                    ids: vec![id],
                    page: None,
                    window: None,
                }),
                form::Came::Shown(page, problems) => Ok(Did {
                    ids: Vec::new(),
                    page: Some((*page, problems)),
                    window: None,
                }),
            };
        }
        let mut window = None;
        let ids = self.act_and(action, &mut window)?;
        Ok(Did {
            ids,
            page: None,
            window,
        })
    }

    fn act_and(&self, action: &Action, window: &mut Option<buttons::Window>) -> R<Vec<i32>> {
        let (model, ids) = action.records();
        let records = self.records(model, ids);
        let act = |args| {
            let address = action.behaviour();
            let address = address.ok_or_else(|| Exc::not_lowered("a wizard by its address"))?;
            self.act_at(&records, address, args)
        };
        match action {
            Action::Create { values, lines, .. } => {
                let mut all = self.dict(values)?;
                if !lines.is_empty() {
                    let line = |line| Ok(command(0, 0, Some(Value::dict(self.dict(line)?))));
                    let lines = lines.iter().map(line).collect::<R<Vec<_>>>()?;
                    all.insert(Value::str("invoice_line_ids"), Value::list(lines))?;
                }
                let all = Args::new().pos(Value::list(vec![Value::dict(all)]));
                self.ids(&act(all)?)
            }
            Action::Write { values, lines, .. } => {
                let line = |line: &Line| {
                    Ok(match line {
                        Line::Create(given) => command(0, 0, Some(Value::dict(self.dict(given)?))),
                        Line::Update(line, given) => {
                            command(1, (*line).into(), Some(Value::dict(self.dict(given)?)))
                        }
                        Line::Delete(line) => command(2, (*line).into(), None),
                    })
                };
                let commands = lines.iter().map(line).collect::<R<Vec<_>>>()?;
                let mut all = self.dict(values)?;
                if !commands.is_empty() {
                    all.insert(Value::str("invoice_line_ids"), Value::list(commands))?;
                }
                act(Args::new().pos(Value::dict(all)))?;
                Ok(ids.to_vec())
            }
            Action::Reverse { values, anew, .. } => {
                let wizard = self.wizard(REVERSAL, ids, values)?;
                let anew = Args::new().kw("is_modify", Value::Bool(*anew));
                self.call(&wizard, "reverse_moves", anew)?;
                Ok(ids.to_vec())
            }
            Action::Pay { values, .. } => {
                let wizard = self.wizard(REGISTER, ids, values)?;
                self.call(&wizard, "action_create_payments", Args::new())?;
                Ok(ids.to_vec())
            }
            Action::Send { values, .. } => {
                let wizard = self.wizard(SENDING, ids, values)?;
                self.call(&wizard, "action_send_and_print", Args::new())?;
                Ok(ids.to_vec())
            }
            Action::CreatePayment { values, .. } => {
                let all = Args::new().pos(Value::list(vec![Value::dict(self.dict(values)?)]));
                self.ids(&act(all)?)
            }
            Action::WritePayment { values, .. } => {
                let all = Args::new().pos(Value::dict(self.dict(values)?));
                act(all)?;
                Ok(ids.to_vec())
            }
            Action::Form { .. } => Err(Exc::not_lowered("a form that is filled in elsewhere")),
            Action::Button { name, answer, .. } => {
                *window = buttons::press(self, &records, name, answer.as_ref())?;
                Ok(ids.to_vec())
            }
            Action::Post(_)
            | Action::Reset(_)
            | Action::Cancel(_)
            | Action::Unlink(_)
            | Action::Reconcile(_)
            | Action::Unreconcile(_)
            | Action::Payment(..) => {
                act(Args::new())?;
                Ok(ids.to_vec())
            }
            Action::Match { what, .. } => {
                act(Args::new().pos(Value::Int(what.with().into())))?;
                Ok(ids.to_vec())
            }
            Action::CreateBank { values, .. } => {
                let all = Args::new().pos(Value::list(vec![Value::dict(self.dict(values)?)]));
                self.ids(&self.call(&records, "create", all)?)
            }
            Action::WriteBank { values, .. } => {
                let all = Args::new().pos(Value::dict(self.dict(values)?));
                self.call(&records, "write", all)?;
                Ok(ids.to_vec())
            }
            Action::UnlinkBank(..) => {
                self.call(&records, "unlink", Args::new())?;
                Ok(ids.to_vec())
            }
            Action::UndoReconciliation(_) => {
                self.call(&records, "action_undo_reconciliation", Args::new())?;
                Ok(ids.to_vec())
            }
        }
    }

    /// A wizard that a user opened on moves and filled in.
    fn wizard(&self, model: &str, moves: &[i32], values: &Given) -> R {
        let env = self.store.env();
        let mut own = Dict::default();
        ops::update(&mut own, &Value::FrozenDict(Rc::clone(&env.context)))?;
        own.insert(Value::str("active_model"), Value::str(MOVE))?;
        let moves = moves.iter().map(|id| Value::Int((*id).into())).collect();
        own.insert(Value::str("active_ids"), Value::list(moves))?;
        let env = Rc::new(Env {
            context: Rc::new(own),
            ..(*env).clone()
        });
        let given = Args::new().pos(Value::dict(self.dict(values)?));
        self.call(&Value::records(model, Vec::new(), env), "create", given)
    }

    /// The move `id` of the company, if the user may see it.
    fn found(&self, company: i32, id: i32) -> R {
        let is = |field: &str, value: i32| {
            let is = [Value::str(field), Value::str("="), Value::Int(value.into())];
            Value::tuple(is.to_vec())
        };
        // Another company's moves may be the user's to see, but in its session.
        let only = Value::list(vec![is("id", id), is("company_id", company)]);
        let moves = self.records(MOVE, &[]);
        self.act_at(&moves, behaviour::at::MOVE_SEARCH, Args::new().pos(only))
    }

    /// The record `id` of this model, if the user may see it in the company. Which those are
    /// Odoo's record rules say, as for a list: a contact has mostly no company.
    fn found_of(&self, model: &str, company: i32, id: i32) -> R {
        if model == MOVE {
            return self.found(company, id);
        }
        let only = vec![Value::str("id"), Value::str("="), Value::Int(id.into())];
        // One that is archived is still there.
        let mut all = Dict::default();
        all.insert(Value::str("active_test"), Value::Bool(false))?;
        let records = self.with_context(&self.records(model, &[]), &Value::dict(all))?;
        let found = self.search(
            &records,
            Args::new().pos(Value::list(vec![Value::tuple(only)])),
        )?;
        // What is asked of it is not asked of archived ones.
        Ok(self.records(model, &self.ids(&found)?))
    }

    /// Search, at the address that it has on the class of these records.
    fn search(&self, records: &Value, asked: Args) -> R {
        let model = match records {
            Value::Records(records) => &*records.model,
            _ => "",
        };
        let address = behaviour::address(model, "search");
        let address = address.ok_or_else(|| Exc::not_lowered(format!("{model}.search()")))?;
        self.act_at(records, address, asked)
    }

    fn records(&self, model: &str, ids: &[i32]) -> Value {
        let ids = ids.iter().map(|id| i64::from(*id)).collect();
        Value::records(model, ids, self.store.env())
    }

    /// An argument as `method_odoo.py` writes it: what JSON has no word for is
    /// an object whose one key says what it is.
    fn argument(&self, json: &Json) -> R {
        let all = |items: &[Json]| {
            items
                .iter()
                .map(|v| self.argument(v))
                .collect::<R<Vec<_>>>()
        };
        let unknown = || Exc::type_error(format!("no argument: {json}"));
        Ok(match json {
            Json::Null => Value::None,
            Json::Bool(b) => Value::Bool(*b),
            Json::String(s) => Value::str(s.as_str()),
            Json::Number(n) => match n.as_i64() {
                Some(n) => Value::Int(n),
                None => Value::Float(n.as_f64().ok_or_else(unknown)?),
            },
            Json::Array(items) => Value::list(all(items)?),
            Json::Object(one) => match one.iter().next().ok_or_else(unknown)? {
                (kind, Json::String(day)) if kind == "date" => Value::Date(Date::parse(day)?),
                (kind, Json::Array(items)) if kind == "tuple" => Value::tuple(all(items)?),
                (kind, Json::Array(items)) if kind == "dict" => {
                    let mut dict = Dict::default();
                    for item in items {
                        let pair = item.as_array().map(Vec::as_slice);
                        let Some([key, value]) = pair else {
                            return Err(unknown());
                        };
                        dict.insert(self.argument(key)?, self.argument(value)?)?;
                    }
                    Value::dict(dict)
                }
                (kind, Json::Array(of)) if kind == "records" => {
                    let [Json::String(model), Json::Array(ids)] = &of[..] else {
                        return Err(unknown());
                    };
                    let ids = ids.iter().map(|id| id.as_i64().ok_or_else(unknown));
                    Value::records(model, ids.collect::<R<_>>()?, self.store.env())
                }
                _ => return Err(unknown()),
            },
        })
    }

    /// Does on `records` what stands at `address`, which must be on their class.
    fn act_at(&self, records: &Value, address: u32, args: Args) -> R {
        let model = match records {
            Value::Records(records) => &*records.model,
            _ => "",
        };
        let method = behaviour::method(address).filter(|_| behaviour::is_on(address, model));
        let method = method.ok_or_else(|| {
            Exc::not_lowered(format!("what stands at {address:#010X}, on {model}"))
        })?;
        self.call(records, method.name, args)
    }

    fn call(&self, of: &Value, method: &'static str, args: Args) -> R {
        ops::call_method(&self.ctx, of, method, args)
    }

    /// The same records with more context.
    fn with_context(&self, records: &Value, more: &Value) -> R {
        let Value::Dict(more) = more else {
            return Err(Exc::type_error("a context"));
        };
        let more = more.borrow();
        let mut args = Args::new();
        for (name, value) in &more.map {
            let Value::Str(name) = &name.0 else {
                return Err(Exc::type_error("a context"));
            };
            args = args.kw(name, value.clone());
        }
        self.call(records, "with_context", args)
    }

    /// The language of the user, or nothing.
    fn language(&self) -> String {
        match self.store.env().context.get(&Value::str("lang")) {
            Some(Value::Str(language)) => language.to_string(),
            _ => String::new(),
        }
    }

    fn ids(&self, records: &Value) -> R<Vec<i32>> {
        let Value::Records(records) = records else {
            return Err(Exc::type_error("records"));
        };
        let id = |id: &i64| i32::try_from(*id).map_err(|e| Exc::type_error(e.to_string()));
        records.ids.iter().map(id).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only a text that somebody had translated has one for each language.
    #[test]
    fn a_field_of_the_database_is_translated_where_it_says_so() {
        let told = |translated| {
            let own = told_of(translated);
            let says = own.get("translate").is_some_and(|by| by == true);
            let not_read = own["?"].as_array().unwrap();
            (says, not_read.iter().any(|name| name == "translate"))
        };
        assert_eq!(told(""), (false, false));
        assert_eq!(told("standard"), (true, false));
        assert_eq!(told("html_translate"), (false, true));
        assert_eq!(class_of("many2one"), "odoo.orm.fields_relational.Many2one");
        assert_eq!(class_of("binary"), "odoo.orm.fields_binary.Binary");
        assert_eq!(class_of("other"), "");
    }
}
