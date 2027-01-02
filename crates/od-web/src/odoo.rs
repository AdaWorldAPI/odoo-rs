//! The database: what the pages ask of it, each in a transaction of its own. Only
//! that of a button is ever committed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, OnceLock, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use od_invoice::buttons::{self, Answer, Asks};
use od_invoice::form::{self, Came, Fills, Page as Form, Problem};
use od_invoice::lines::{self, Match};
use od_invoice::question::Question;
use od_invoice::read::{self, Company, Document, Kind, Page, Printed, Wanted};
use od_invoice::wizard::{Entry, Steps, Window as Wizard};
use od_invoice::{Action, ActionError, Context, Given, Hot, Kept, Near, Servers};
use postgres::{Client, IsolationLevel, NoTls, Transaction};
use ruff_python_polyfill::Date;
use tokio::sync::Semaphore;

use crate::pages::MOVE;
use crate::settings::Storage;
use crate::workers::Workers;

/// How many ask at once. The compiled methods have a large stack each.
pub const AT_ONCE: usize = 4;
/// How long one waits for a turn, the connection and the answer.
const PATIENCE: Duration = Duration::from_secs(30);
/// How long the database works on one statement, and how long it waits for what
/// somebody else holds. Who asked may be gone by then, but the turn is taken until
/// the statement ends.
const DEADLINES: &str = "SET LOCAL statement_timeout = '15s'; SET LOCAL lock_timeout = '5s'";
/// What Odoo does again when the database says it, and how often it tries.
const CONFLICTS: [&str; 2] = [
    "psycopg2.errors.SerializationFailure",
    "psycopg2.errors.DeadlockDetected",
];
/// What the database says when a row may not be as it is.
const REFUSES: [&str; 3] = [
    "psycopg2.errors.CheckViolation",
    "psycopg2.errors.NotNullViolation",
    "psycopg2.errors.UniqueViolation",
];
const TRIES: usize = 5;
/// Python of the Odoo that writes this database: 3.12.
const PYTHON_MINOR: u8 = 12;

/// Why there is no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failed {
    /// Odoo's words for somebody who may not.
    Refused(String),
    /// Something of this database is not here yet; it says what.
    Unsupported(String),
    /// Nobody answers. The log has more.
    Away,
    /// Somebody else was writing at the same time, more than once.
    Busy,
    /// Nobody said whether it was kept.
    Unsure,
}

impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(what) => write!(f, "refused: {what}"),
            Self::Unsupported(what) => write!(f, "unsupported: {what}"),
            Self::Away => f.write_str("the database does not answer"),
            Self::Busy => f.write_str("others write at the same time"),
            Self::Unsure => f.write_str("whether it was kept is not known"),
        }
    }
}

impl From<ActionError> for Failed {
    fn from(e: ActionError) -> Self {
        match e {
            ActionError::Refused(e) => Self::Refused(e.message),
            ActionError::Unsupported(what) if CONFLICTS.iter().any(|c| what.starts_with(c)) => {
                Self::Busy
            }
            // Odoo's tables refuse what has to be there, which has the whole row in its words.
            ActionError::Unsupported(what) if REFUSES.iter().any(|c| what.starts_with(c)) => {
                let text = "Es fehlt eine Angabe, oder zwei passen nicht zusammen, zum Beispiel \
                            hat eine Zeile kein Konto. Es wurde nichts geändert.";
                Self::Refused(text.to_owned())
            }
            // The database's own words, as that a statement took too long.
            ActionError::Unsupported(what) if what.starts_with("psycopg2.") => {
                eprintln!("od-web: the database: {what}");
                Self::Away
            }
            ActionError::Unsupported(what) => Self::Unsupported(what),
        }
    }
}

/// Neither the address nor the password is said, here or in the log.
fn away(e: &postgres::Error) -> Failed {
    let code = e.code().map_or("no answer", |code| code.code());
    eprintln!("od-web: the database: {code}");
    Failed::Away
}

/// A transaction as Odoo has them, with the deadlines.
fn begun(client: &mut Client) -> Result<Transaction<'_>, Failed> {
    let tx = client.build_transaction();
    let tx = tx.isolation_level(IsolationLevel::RepeatableRead).start();
    let mut tx = tx.map_err(|e| away(&e))?;
    tx.batch_execute(DEADLINES).map_err(|e| away(&e))?;
    Ok(tx)
}

/// What somebody sent from a page.
#[derive(Debug, Clone, PartialEq)]
pub enum Sent {
    /// The answer to a question, with the boxes that are ticked.
    Boxes(Given),
    /// What a button below the lines is for: a journal item, or a partial reconciliation.
    With(i32),
    /// A window that is filled in, by the names of its fields: to look at what follows,
    /// or to press the button of this method there.
    Wizard {
        fields: BTreeMap<String, String>,
        does: Option<String>,
    },
}

/// What a window that is filled in came to.
enum Filled {
    /// To be looked at, with what there is to say about it.
    Shown(Box<Wizard>, Option<String>),
    /// To be done with these changes, by this method.
    Do(Steps, String),
}

/// Take over what somebody sent of a window that is filled in. When Odoo changes more
/// than that, they see it before anything is done.
fn filled(
    fields: &BTreeMap<String, String>,
    does: Option<&str>,
    mut open: impl FnMut(Steps) -> Result<Option<Wizard>, Failed>,
) -> Result<Option<Filled>, Failed> {
    let before = fields.get("steps").map(|steps| serde_json::from_str(steps));
    let before: Option<Result<Steps, _>> = before;
    // Each is made again, which takes its time.
    let few = |steps: &Steps| steps.len() <= STEPS && steps.iter().all(|step| !step.is_empty());
    let Some(before) = before.and_then(Result::ok).filter(few) else {
        return Ok(None);
    };
    let earlier = before.len();
    let Some(known) = open(before)? else {
        return Ok(None);
    };
    let steps = match known.changes(fields) {
        Ok(steps) => steps,
        Err(field) => {
            let told = format!("Das geht hier nicht: {field}");
            return Ok(Some(Filled::Shown(Box::new(known), Some(told))));
        }
    };
    // A button that it does not have now does nothing.
    let done = |now: &Wizard, steps: Steps| {
        let does = does.filter(|does| now.can(does))?;
        Some(Filled::Do(steps, does.to_owned()))
    };
    if does.is_some() && known.has_steps(&steps) {
        return Ok(done(&known, steps));
    }
    let Some(now) = open(steps.clone())? else {
        return Ok(None);
    };
    // Only what was changed on this page: of what was changed before somebody has seen
    // what became of it.
    let new = || steps.iter().skip(earlier).flatten();
    let changed: BTreeSet<&str> = new().map(|(name, _)| name.as_str()).collect();
    let others = |of: &Wizard| -> Vec<Entry> {
        let mut all = of.entries.clone();
        all.retain(|entry| !matches!(entry, Entry::Field(field) if changed.contains(&*field.name)));
        all
    };
    let kept = new().all(|(name, value)| now.has(name, value));
    let same = kept && now.warning.is_none() && others(&known) == others(&now);
    if does.is_some() && same {
        return Ok(done(&now, steps));
    }
    let told = "Odoo hat danach noch etwas angepasst. Es ist noch nichts geschehen.";
    let told = does.map(|_| told.to_owned());
    Ok(Some(Filled::Shown(Box::new(now), told)))
}

fn press_once(
    client: &mut Client,
    beside: Beside,
    user: i32,
    company: i32,
    (on, id): (&'static str, i32),
    name: &str,
    sent: Option<&Sent>,
) -> Result<Option<Pressed>, Failed> {
    let mut tx = begun(client)?;
    let companies = read::companies(&mut tx, user).map_err(|e| away(&e))?;
    if !companies.iter().any(|c| c.id == company) {
        return Ok(None);
    }
    let context = Odoo::context(&mut tx, user, beside)?;
    if let Some(Sent::With(with)) = sent {
        let what = Match::of(name, *with).filter(|_| on == MOVE);
        let Some(what) = what else {
            return Ok(Some(Pressed::Gone));
        };
        if !lines::can_match(&mut tx, context, company, id, what)? {
            return Ok(Some(Pressed::Gone));
        }
        od_invoice::perform(&mut tx, context, &Action::Match { id, what })?;
        kept(tx)?;
        return Ok(Some(Pressed::Done(None)));
    }
    let has = buttons::of(&mut tx, context, company, on, id)?;
    if !has.iter().any(|button| button.name == name) {
        return Ok(Some(Pressed::Gone));
    }
    // Without the commit below the transaction is taken back.
    let answer = match sent {
        None | Some(Sent::With(_)) => None,
        Some(Sent::Boxes(boxes)) => Some(Answer::Boxes(boxes.clone())),
        Some(Sent::Wizard { fields, does }) => {
            let open = |steps| {
                let change = Some(Answer::Change(steps));
                let window = buttons::press_on(&mut tx, context, on, id, name, change)?;
                Ok(match window.and_then(|window| window.asks) {
                    Some(Asks::Wizard(window)) => Some(window),
                    _ => None,
                })
            };
            match filled(fields, does.as_deref(), open)? {
                None => return Ok(Some(Pressed::Gone)),
                Some(Filled::Shown(window, told)) => {
                    return Ok(Some(Pressed::Fills(window, told)));
                }
                Some(Filled::Do(steps, does)) => Some(Answer::Do(steps, does)),
            }
        }
    };
    let window = buttons::press_on(&mut tx, context, on, id, name, answer)?;
    let done = match window {
        // Nothing but the record of the window was made, and the answer makes its own.
        Some(window) => match window.asks {
            Some(Asks::Question(question)) => return Ok(Some(Pressed::Asks(question))),
            Some(Asks::Wizard(window)) => {
                return Ok(Some(Pressed::Fills(Box::new(window), None)));
            }
            None => match window.shows {
                Some((id, kind)) => Pressed::Shows(id, kind),
                None => Pressed::Done(Some(window.title)),
            },
        },
        None => Pressed::Done(None),
    };
    kept(tx)?;
    Ok(Some(done))
}

/// What became of a form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filed {
    /// It is kept, as this move.
    Kept(i32),
    /// Nothing was kept: this is to be looked at, with what is not clear yet.
    Shown(Box<Form>, Vec<Problem>),
}

fn form_once(
    client: &mut Client,
    beside: Beside,
    user: i32,
    company: i32,
    of: &Of,
    fills: &Fills,
) -> Result<Option<Filed>, Failed> {
    let mut tx = begun(client)?;
    let companies = read::companies(&mut tx, user).map_err(|e| away(&e))?;
    if !companies.iter().any(|c| c.id == company) {
        return Ok(None);
    }
    let context = Odoo::context(&mut tx, user, beside)?;
    let on = (of.model, of.id);
    // One that the user may not see or not change is none, as on the other pages.
    if !read::fills(&mut tx, context, company, on)? {
        return Ok(None);
    }
    match form::on_page(
        &mut tx,
        context,
        company,
        on,
        of.context.clone(),
        fills.clone(),
    )? {
        Came::Shown(page, problems) => Ok(Some(Filed::Shown(page, problems))),
        Came::Written(id) => {
            kept(tx)?;
            Ok(Some(Filed::Kept(id)))
        }
    }
}

/// End a transaction for good.
fn kept(tx: Transaction<'_>) -> Result<(), Failed> {
    tx.commit().map_err(|e| match e.code() {
        Some(code) if ["40001", "40P01"].contains(&code.code()) => Failed::Busy,
        // The database refused it, or was gone before it could say so.
        Some(_) => away(&e),
        None => {
            away(&e);
            Failed::Unsure
        }
    })
}

/// Whose form it is: that of this record, or of a new one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Of {
    pub model: &'static str,
    pub id: Option<i32>,
    /// What the list that it is opened from has in its context.
    pub context: serde_json::Value,
}

/// What became of a button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pressed {
    /// It was done, and this is the window that Odoo opens then.
    Done(Option<String>),
    /// It was done, and Odoo shows this move then: its id and type.
    Shows(i32, String),
    /// Nothing was done: Odoo asks this first.
    Asks(Question),
    /// Nothing was done: this is to be filled in, and what there is to say about it.
    Fills(Box<Wizard>, Option<String>),
    /// The move does not have it now.
    Gone,
}

/// What there is beside the database, for as long as the process runs.
#[derive(Clone, Copy)]
struct Beside {
    filestore: Option<&'static Path>,
    /// What the pages and the buttons keep of the modules, models and rights.
    kept: &'static Kept,
    servers: Servers,
}

/// The server of Odoo that says whether a contact is in the Peppol network, asked from a
/// thread that serves no page meanwhile.
fn look_up(url: &str) -> Result<(u16, String), String> {
    static HTTP: LazyLock<web_login::ReqwestHttp> = LazyLock::new(web_login::ReqwestHttp::new);
    let runtime = RUNTIME.get().ok_or("nobody asks")?;
    let answer = runtime.block_on(web_login::OidcHttp::get(&*HTTP, url))?;
    let text = String::from_utf8(answer).map_err(|e| e.to_string())?;
    // Any other status is an error there.
    Ok((200, text))
}

static RUNTIME: OnceLock<tokio::runtime::Handle> = OnceLock::new();

#[derive(Clone)]
pub struct Odoo {
    config: postgres::Config,
    beside: Beside,
    lanes: Option<&'static Lanes>,
    turns: Arc<Semaphore>,
    workers: Workers,
    /// Connections that nobody uses now, and since when. They are never dropped with this:
    /// one that is closed blocks, which a thread of the server may not.
    idle: &'static Mutex<Vec<(Client, Instant)>>,
}

/// The hot tier, for one page at a time: others ask the database meanwhile.
struct Lanes {
    near: Near,
    turn: Mutex<()>,
    compare: bool,
}

impl Lanes {
    /// Whoever holds this has the lanes.
    fn hold(&self) -> Option<MutexGuard<'_, ()>> {
        match self.turn.try_lock() {
            Ok(held) => Some(held),
            Err(TryLockError::Poisoned(held)) => Some(held.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    }

    /// Say what this transaction sees, and read what the lanes do not have.
    fn begin(&self, tx: &mut Transaction<'_>) -> Result<(), String> {
        let mut hot = self.near.lock().unwrap_or_else(|poisoned| {
            // Somebody stopped in the middle: nothing of it is an answer.
            self.near.clear_poison();
            let mut hot = poisoned.into_inner();
            *hot = Hot::new(self.compare);
            hot
        });
        hot.begin(tx).map_err(|e| e.to_string())
    }
}

/// How many changes a window takes before somebody has to open it anew.
const STEPS: usize = 100;
/// How long a connection is kept for the next page.
const KEPT: Duration = Duration::from_secs(60);
/// How long it may take to say that it is there.
const ANSWERS: Duration = Duration::from_secs(1);

/// A connection that was used just now and is still there.
fn unused(idle: &Mutex<Vec<(Client, Instant)>>) -> Option<Client> {
    let mut idle = idle.lock().unwrap_or_else(PoisonError::into_inner);
    idle.retain(|(client, since)| since.elapsed() < KEPT && !client.is_closed());
    let (mut client, _) = idle.pop()?;
    drop(idle);
    // The database may have been started again since.
    client.is_valid(ANSWERS).ok()?;
    Some(client)
}

impl Odoo {
    /// The filestore, the lanes and what is kept are there for as long as the process runs.
    #[must_use]
    pub fn new(
        mut config: postgres::Config,
        filestore: Option<std::path::PathBuf>,
        storage: Storage,
        peppol_lookup: bool,
    ) -> Self {
        let servers = match (peppol_lookup, tokio::runtime::Handle::try_current()) {
            (true, Ok(runtime)) => {
                RUNTIME.get_or_init(|| runtime);
                Servers::Peppol(look_up)
            }
            _ => Servers::Unasked,
        };
        config.application_name("od-web");
        if config.get_connect_timeout().is_none() {
            config.connect_timeout(Duration::from_secs(5));
        }
        let compare = storage == Storage::LanceGraph { compare: true };
        Self {
            config,
            beside: Beside {
                filestore: filestore.map(|path| &*Box::leak(path.into_boxed_path())),
                kept: Box::leak(Box::new(Kept::new(compare))),
                servers,
            },
            lanes: match storage {
                Storage::PostgreSql => None,
                Storage::LanceGraph { compare } => Some(&*Box::leak(Box::new(Lanes {
                    near: Arc::new(Mutex::new(Hot::new(compare))),
                    turn: Mutex::new(()),
                    compare,
                }))),
            },
            turns: Arc::new(Semaphore::new(AT_ONCE)),
            workers: Workers::default(),
            idle: Box::leak(Box::default()),
        }
    }

    /// Run `ask` where it may block. A turn is given back when it has ended, also
    /// when nobody waits for it any more.
    async fn turn<T: Send + 'static>(
        &self,
        ask: impl FnOnce(&mut Transaction<'_>, Option<&'static Near>) -> Result<T, Failed>
            + Send
            + 'static,
    ) -> Result<T, Failed> {
        let lanes = self.lanes;
        self.connected(Failed::Away, move |client| {
            let held = lanes.and_then(|lanes| Some((lanes, lanes.hold()?)));
            let mut tx = begun(client)?;
            let mut near = None;
            if let Some((lanes, _)) = &held {
                match lanes.begin(&mut tx) {
                    Ok(()) => near = Some(&lanes.near),
                    // The database alone can answer as well.
                    Err(e) => {
                        eprintln!("od-web: the lanes: {e}");
                        tx.rollback().map_err(|e| away(&e))?;
                        tx = begun(client)?;
                    }
                }
            }
            let done = ask(&mut tx, near);
            // What was done to make a page is taken back.
            tx.rollback().map_err(|e| away(&e))?;
            done
        })
        .await
    }

    /// Run `work` with a connection. Once it runs it is `late` that is said when it
    /// takes too long.
    async fn connected<T: Send + 'static>(
        &self,
        late: Failed,
        work: impl FnOnce(&mut Client) -> Result<T, Failed> + Send + 'static,
    ) -> Result<T, Failed> {
        let (turns, config) = (Arc::clone(&self.turns), self.config.clone());
        let idle = self.idle;
        let turn = tokio::time::timeout(PATIENCE, turns.acquire_owned()).await;
        let Ok(Ok(turn)) = turn else {
            return Err(Failed::Away);
        };
        let ran = self.workers.run(turn, move || {
            let mut client = match unused(idle) {
                Some(client) => client,
                None => config.connect(NoTls).map_err(|e| away(&e))?,
            };
            let done = work(&mut client);
            // One on which something went wrong is not used again.
            if done.is_ok() {
                let mut idle = idle.lock().unwrap_or_else(PoisonError::into_inner);
                idle.push((client, Instant::now()));
            }
            done
        });
        let ran = ran.map_err(|e| {
            eprintln!("od-web: no thread: {e}");
            Failed::Away
        })?;
        match tokio::time::timeout(PATIENCE, ran).await {
            Ok(Ok(done)) => done,
            Ok(Err(e)) => {
                eprintln!("od-web: {e}");
                Err(late)
            }
            Err(_) => Err(late),
        }
    }

    /// Press the button `name` on a record of the company, by its model and id, if `user` has it there now.
    /// What Odoo does then is kept, or nothing of it. `sent` is for the window that it
    /// opens. There is no answer when the company is not the user's.
    pub async fn press(
        &self,
        user: i32,
        company: i32,
        (on, id): (&'static str, i32),
        name: String,
        sent: Option<Sent>,
    ) -> Result<Option<Pressed>, Failed> {
        let beside = self.beside;
        let method = name.clone();
        let done = self.connected(Failed::Unsure, move |client| {
            let mut tries = 1;
            loop {
                match press_once(
                    client,
                    beside,
                    user,
                    company,
                    (on, id),
                    &method,
                    sent.as_ref(),
                ) {
                    Err(Failed::Busy) if tries < TRIES => tries += 1,
                    done => return done,
                }
            }
        });
        let done = done.await;
        // Who did what, without what Odoo says of customers.
        let what = match &done {
            Ok(Some(Pressed::Done(None) | Pressed::Shows(..))) => "done",
            Ok(Some(Pressed::Done(Some(_)))) => "done, and Odoo asks something",
            Ok(Some(Pressed::Asks(_) | Pressed::Fills(..))) => "not done, and Odoo asks first",
            Ok(_) => "not there",
            Err(Failed::Refused(_)) => "refused",
            Err(Failed::Unsupported(_)) => "unsupported",
            Err(Failed::Away | Failed::Busy) => "not done",
            Err(Failed::Unsure) => "perhaps done",
        };
        eprintln!("od-web: user {user}, {on} {id}, {name}: {what}");
        done
    }

    /// Open a form, or do with it what somebody sent. There is no answer when
    /// the company is not the user's, or the record is none for them.
    pub async fn form(
        &self,
        user: i32,
        company: i32,
        of: Of,
        fills: Fills,
    ) -> Result<Option<Filed>, Failed> {
        let beside = self.beside;
        let what = match of.id {
            Some(id) => format!("{} {id}", of.model),
            None => format!("a new {}", of.model),
        };
        let writes = match &fills {
            Fills::Steps(_) => true,
            Fills::Sent(sent) => sent.save,
            Fills::Opens => false,
        };
        let late = if writes { Failed::Unsure } else { Failed::Away };
        let done = self.connected(late, move |client| {
            let mut tries = 1;
            loop {
                match form_once(client, beside, user, company, &of, &fills) {
                    Err(Failed::Busy) if tries < TRIES => tries += 1,
                    done => return done,
                }
            }
        });
        let done = done.await;
        if writes {
            let became = match &done {
                Ok(Some(Filed::Kept(id))) => format!("written as {id}"),
                Ok(_) => "not written".to_owned(),
                Err(Failed::Unsure) => "perhaps written".to_owned(),
                Err(_) => "refused".to_owned(),
            };
            eprintln!("od-web: user {user}, form of {what}: {became}");
        }
        done
    }

    /// Who asks, on the day that it is there.
    fn context(tx: &mut Transaction<'_>, user: i32, beside: Beside) -> Result<Context, Failed> {
        let today = tx.query_opt(
            "SELECT (now() AT TIME ZONE COALESCE(NULLIF(p.tz, ''), 'UTC'))::date::text
               FROM res_users u JOIN res_partner p ON p.id = u.partner_id
              WHERE u.id = $1 AND u.active",
            &[&user],
        );
        let today = today.map_err(|e| away(&e))?;
        let today: String = today
            .ok_or_else(|| Failed::Refused("no such user".to_owned()))?
            .get(0);
        Ok(Context {
            user,
            today: Date::parse(&today).map_err(|e| Failed::Unsupported(e.to_string()))?,
            python_minor: PYTHON_MINOR,
            filestore: beside.filestore,
            near: None,
            kept: Some(beside.kept),
            servers: beside.servers,
            // Nobody does yet.
            sends: false,
        })
    }

    /// What a page of moves shows, asked in one go: all companies of the user, and of
    /// one of them the moves that are wanted. There is no answer when the company is
    /// not the user's.
    pub async fn moves(
        &self,
        user: i32,
        wanted: Wanted,
    ) -> Result<Option<(Vec<Company>, Page)>, Failed> {
        let beside = self.beside;
        self.turn(move |tx, near| {
            let companies = read::companies(tx, user).map_err(|e| away(&e))?;
            if !companies.iter().any(|c| c.id == wanted.company) {
                return Ok(None);
            }
            let context = Context {
                near,
                ..Self::context(tx, user, beside)?
            };
            let page = read::page(tx, context, &wanted)?;
            Ok(page.map(|page| (companies, page)))
        })
        .await
    }

    /// The first company of the user.
    pub async fn home(&self, user: i32) -> Result<Option<i32>, Failed> {
        let all = self.turn(move |tx, _| read::companies(tx, user).map_err(|e| away(&e)));
        Ok(all.await?.first().map(|company| company.id))
    }

    pub async fn document(
        &self,
        user: i32,
        company: i32,
        id: i32,
        kind: Kind,
    ) -> Result<Option<Document>, Failed> {
        let beside = self.beside;
        self.turn(move |tx, near| {
            let companies = read::companies(tx, user).map_err(|e| away(&e))?;
            if !companies.iter().any(|c| c.id == company) {
                return Ok(None);
            }
            let context = Context {
                near,
                ..Self::context(tx, user, beside)?
            };
            Ok(read::document(tx, context, company, id, kind)?)
        })
        .await
    }

    /// The document as a file to print.
    pub async fn printed(
        &self,
        user: i32,
        company: i32,
        id: i32,
        kind: Kind,
    ) -> Result<Option<Printed>, Failed> {
        let beside = self.beside;
        self.turn(move |tx, near| {
            let companies = read::companies(tx, user).map_err(|e| away(&e))?;
            if !companies.iter().any(|c| c.id == company) {
                return Ok(None);
            }
            let context = Context {
                near,
                ..Self::context(tx, user, beside)?
            };
            Ok(read::printed(tx, context, company, id, kind)?)
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use od_invoice::wizard::{Field, Input};

    use super::*;

    /// The window after some changes, with this amount and currency.
    fn window(steps: &Steps, amount: &str, currency: i64) -> Wizard {
        let field = |name: &str, input| {
            Entry::Field(Field {
                name: name.to_owned(),
                caption: name.to_owned(),
                text: String::new(),
                required: false,
                input: Some(input),
            })
        };
        let one = |id: i64| (id.to_string(), String::new(), id == currency);
        Wizard {
            title: String::new(),
            entries: vec![
                field("amount", Input::Number(amount.to_owned())),
                field("currency_id", Input::One(vec![one(1), one(2)])),
            ],
            warning: None,
            does: vec![("pay".to_owned(), String::new())],
            cancel: String::new(),
            only_makes: false,
            steps: serde_json::to_string(steps).unwrap(),
        }
    }

    /// Odoo gives 119 of the first currency and 130 of the second, unless somebody
    /// asked for another amount last. It takes no amount above 1000.
    fn open(steps: Steps) -> Result<Option<Wizard>, Failed> {
        let (mut amount, mut currency) = (119.0, 1);
        for (name, value) in steps.iter().flatten() {
            if name == "amount" {
                amount = value.as_f64().unwrap().min(1000.0);
            } else {
                currency = value.as_i64().unwrap();
                amount = if currency == 1 { 119.0 } else { 130.0 };
            }
        }
        Ok(Some(window(&steps, &amount.to_string(), currency)))
    }

    /// Whether it is paid at once.
    fn pays(steps: &str, amount: &str, currency: &str) -> bool {
        let sent = [
            ("steps", steps),
            ("amount", amount),
            ("currency_id", currency),
        ];
        let sent = sent.map(|(name, value)| (name.to_owned(), value.to_owned()));
        match filled(&BTreeMap::from(sent), Some("pay"), open) {
            Ok(Some(Filled::Do(_, does))) => does == "pay",
            Ok(Some(Filled::Shown(_, told))) => {
                assert!(told.is_some());
                false
            }
            _ => panic!("no window"),
        }
    }

    #[test]
    fn what_nobody_has_seen_is_not_paid() {
        assert!(pays("[]", "119", "1"));
        assert!(pays("[]", "50", "1"));
        // The amount follows the currency.
        assert!(!pays("[]", "119", "2"));
        assert!(pays(r#"[[["currency_id",2]]]"#, "130", "2"));
        // Also when somebody changed the amount before.
        let earlier = r#"[[["amount",50.0]],[["amount",119.0]]]"#;
        assert!(!pays(earlier, "119", "2"));
        // Odoo makes something else of what was asked for.
        assert!(!pays("[]", "2000", "1"));
    }

    #[test]
    fn what_came_before_has_an_end() {
        let ask = |steps: &str| {
            let sent = [("steps", steps), ("amount", "50"), ("currency_id", "1")];
            let sent = sent.map(|(name, value)| (name.to_owned(), value.to_owned()));
            let done = filled(&BTreeMap::from(sent), None, open).unwrap();
            done.is_some()
        };
        let many = |n| format!("[{}]", vec![r#"[["amount",7.0]]"#; n].join(","));
        assert!(ask(&many(STEPS)));
        assert!(!ask(&many(STEPS + 1)));
        assert!(!ask("[[]]"));
        assert!(!ask("{}"));
    }

    #[test]
    fn a_window_does_only_what_it_has() {
        for amount in ["119", "50"] {
            let sent = [("steps", "[]"), ("amount", amount), ("currency_id", "1")];
            let sent = sent.map(|(name, value)| (name.to_owned(), value.to_owned()));
            let sent = BTreeMap::from(sent);
            assert!(filled(&sent, Some("unlink"), open).unwrap().is_none());
            assert!(filled(&sent, Some("pay"), open).unwrap().is_some());
        }
    }
}
