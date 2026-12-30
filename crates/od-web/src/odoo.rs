//! The database: what the pages ask of it, each in a transaction of its own. Only
//! that of a button is ever committed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use od_invoice::buttons::{self, Answer, Asks, Button};
use od_invoice::pay::{Entry, Steps, Window as Payment};
use od_invoice::question::Question;
use od_invoice::read::{self, Company, Document, Kind, Listed};
use od_invoice::{ActionError, Context, Given};
use postgres::{Client, IsolationLevel, NoTls, Transaction};
use ruff_python_polyfill::Date;
use serde_json::Value as Json;
use tokio::sync::Semaphore;

/// How many ask at once. The compiled methods have a large stack each.
const AT_ONCE: usize = 4;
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
    /// The window of a payment, by the names of its fields: to look at what follows,
    /// or to pay.
    Payment {
        fields: BTreeMap<String, String>,
        pay: bool,
    },
}

/// What a window of a payment came to.
enum Filled {
    /// To be looked at, with what there is to say about it.
    Shown(Box<Payment>, Option<String>),
    /// To be paid with these changes.
    Pay(Steps),
}

/// Take over what somebody sent of the window of a payment. When Odoo changes more
/// than that, they see it before anything is paid.
fn filled(
    fields: &BTreeMap<String, String>,
    pay: bool,
    mut open: impl FnMut(Steps) -> Result<Option<Payment>, Failed>,
) -> Result<Option<Filled>, Failed> {
    let before = fields.get("steps").map(|steps| serde_json::from_str(steps));
    let before: Option<Result<Steps, _>> = before;
    let Some(Ok(before)) = before else {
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
    if pay && known.has_steps(&steps) {
        return Ok(Some(Filled::Pay(steps)));
    }
    let Some(now) = open(steps.clone())? else {
        return Ok(None);
    };
    // Only what was changed on this page: of what was changed before somebody has seen
    // what became of it.
    let new = || steps.iter().skip(earlier).flatten();
    let changed: BTreeSet<&str> = new().map(|(name, _)| name.as_str()).collect();
    let others = |of: &Payment| -> Vec<Entry> {
        let mut all = of.entries.clone();
        all.retain(|entry| !matches!(entry, Entry::Field(field) if changed.contains(&*field.name)));
        all
    };
    let kept = new().all(|(name, value)| now.has(name, value));
    let same = kept && now.warning.is_none() && others(&known) == others(&now);
    Ok(Some(match (pay, same) {
        (true, true) => Filled::Pay(steps),
        (true, false) => {
            let told = "Odoo hat danach noch etwas angepasst. Es ist noch nichts gezahlt.";
            Filled::Shown(Box::new(now), Some(told.to_owned()))
        }
        (false, _) => Filled::Shown(Box::new(now), None),
    }))
}

fn press_once(
    client: &mut Client,
    filestore: Option<&'static Path>,
    user: i32,
    company: i32,
    id: i32,
    name: &str,
    sent: Option<&Sent>,
) -> Result<Option<Pressed>, Failed> {
    let mut tx = begun(client)?;
    let companies = read::companies(&mut tx, user).map_err(|e| away(&e))?;
    if !companies.iter().any(|c| c.id == company) {
        return Ok(None);
    }
    let context = Odoo::context(&mut tx, user, filestore)?;
    let has = buttons::of(&mut tx, context, company, id)?;
    if !has.iter().any(|button| button.name == name) {
        return Ok(Some(Pressed::Gone));
    }
    // Without the commit below the transaction is taken back.
    let answer = match sent {
        None => None,
        Some(Sent::Boxes(boxes)) => Some(Answer::Boxes(boxes.clone())),
        Some(Sent::Payment { fields, pay }) => {
            let open = |steps| {
                let change = Some(Answer::Change(steps));
                let window = buttons::press_on(&mut tx, context, id, name, change)?;
                Ok(match window.and_then(|window| window.asks) {
                    Some(Asks::Payment(window)) => Some(window),
                    _ => None,
                })
            };
            match filled(fields, *pay, open)? {
                None => return Ok(Some(Pressed::Gone)),
                Some(Filled::Shown(window, told)) => {
                    return Ok(Some(Pressed::Pays(window, told)));
                }
                Some(Filled::Pay(steps)) => Some(Answer::Pay(steps)),
            }
        }
    };
    let window = buttons::press_on(&mut tx, context, id, name, answer)?;
    let window = match window {
        // Nothing but the record of the window was made, and the answer makes its own.
        Some(window) => match window.asks {
            Some(Asks::Question(question)) => return Ok(Some(Pressed::Asks(question))),
            Some(Asks::Payment(window)) => {
                return Ok(Some(Pressed::Pays(Box::new(window), None)));
            }
            None => Some(window.title),
        },
        None => None,
    };
    match tx.commit() {
        Ok(()) => Ok(Some(Pressed::Done(window))),
        Err(e) => Err(match e.code() {
            Some(code) if ["40001", "40P01"].contains(&code.code()) => Failed::Busy,
            // The database refused it, or was gone before it could say so.
            Some(_) => away(&e),
            None => {
                away(&e);
                Failed::Unsure
            }
        }),
    }
}

/// Which moves of which company, how many, and which one with all of its form.
pub struct Wanted {
    pub company: i32,
    pub domain: Json,
    pub columns: Vec<String>,
    pub offset: u32,
    pub limit: u32,
    pub open: Option<i32>,
    pub form: Vec<String>,
    /// Whether the buttons of that one are wanted too.
    pub buttons: bool,
}

pub struct Moves {
    pub companies: Vec<Company>,
    pub listed: Listed,
    pub open: Option<Listed>,
    pub buttons: Vec<Button>,
}

/// What became of a button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pressed {
    /// It was done, and this is the window that Odoo opens then.
    Done(Option<String>),
    /// Nothing was done: Odoo asks this first.
    Asks(Question),
    /// Nothing was done: this is to be filled in, and what there is to say about it.
    Pays(Box<Payment>, Option<String>),
    /// The move does not have it now.
    Gone,
}

#[derive(Clone)]
pub struct Odoo {
    config: postgres::Config,
    filestore: Option<&'static Path>,
    turns: Arc<Semaphore>,
}

impl Odoo {
    /// The filestore is read for as long as the process runs.
    #[must_use]
    pub fn new(mut config: postgres::Config, filestore: Option<std::path::PathBuf>) -> Self {
        config.application_name("od-web");
        if config.get_connect_timeout().is_none() {
            config.connect_timeout(Duration::from_secs(5));
        }
        Self {
            config,
            filestore: filestore.map(|path| &*Box::leak(path.into_boxed_path())),
            turns: Arc::new(Semaphore::new(AT_ONCE)),
        }
    }

    /// Run `ask` where it may block. A turn is given back when it has ended, also
    /// when nobody waits for it any more.
    async fn turn<T: Send + 'static>(
        &self,
        ask: impl FnOnce(&mut Transaction<'_>) -> Result<T, Failed> + Send + 'static,
    ) -> Result<T, Failed> {
        self.connected(Failed::Away, move |client| {
            let mut tx = begun(client)?;
            let done = ask(&mut tx);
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
        let turn = tokio::time::timeout(PATIENCE, turns.acquire_owned()).await;
        let Ok(Ok(turn)) = turn else {
            return Err(Failed::Away);
        };
        let ran = tokio::task::spawn_blocking(move || {
            let _turn = turn;
            let mut client = config.connect(NoTls).map_err(|e| away(&e))?;
            work(&mut client)
        });
        match tokio::time::timeout(PATIENCE, ran).await {
            Ok(Ok(done)) => done,
            Ok(Err(e)) => {
                eprintln!("od-web: {e}");
                Err(late)
            }
            Err(_) => Err(late),
        }
    }

    /// Press the button `name` on a move of the company, if `user` has it there now.
    /// What Odoo does then is kept, or nothing of it. `sent` is for the window that it
    /// opens. There is no answer when the company is not the user's.
    pub async fn press(
        &self,
        user: i32,
        company: i32,
        id: i32,
        name: String,
        sent: Option<Sent>,
    ) -> Result<Option<Pressed>, Failed> {
        let filestore = self.filestore;
        let method = name.clone();
        let done = self.connected(Failed::Unsure, move |client| {
            let mut tries = 1;
            loop {
                match press_once(client, filestore, user, company, id, &method, sent.as_ref()) {
                    Err(Failed::Busy) if tries < TRIES => tries += 1,
                    done => return done,
                }
            }
        });
        let done = done.await;
        // Who did what, without what Odoo says of customers.
        let what = match &done {
            Ok(Some(Pressed::Done(None))) => "done",
            Ok(Some(Pressed::Done(Some(_)))) => "done, and Odoo asks something",
            Ok(Some(Pressed::Asks(_) | Pressed::Pays(..))) => "not done, and Odoo asks first",
            Ok(_) => "not there",
            Err(Failed::Refused(_)) => "refused",
            Err(Failed::Unsupported(_)) => "unsupported",
            Err(Failed::Away | Failed::Busy) => "not done",
            Err(Failed::Unsure) => "perhaps done",
        };
        eprintln!("od-web: user {user}, move {id}, {name}: {what}");
        done
    }

    /// Who asks, on the day that it is there.
    fn context(
        tx: &mut Transaction<'_>,
        user: i32,
        filestore: Option<&'static Path>,
    ) -> Result<Context, Failed> {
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
            filestore,
            offline: false,
        })
    }

    /// What a page of moves shows, asked in one go: all companies of the user, and of
    /// one of them the moves that are wanted, and one more on its own. There is no
    /// answer when the company is not the user's.
    pub async fn moves(&self, user: i32, wanted: Wanted) -> Result<Option<Moves>, Failed> {
        let filestore = self.filestore;
        self.turn(move |tx| {
            let companies = read::companies(tx, user).map_err(|e| away(&e))?;
            if !companies.iter().any(|c| c.id == wanted.company) {
                return Ok(None);
            }
            let context = Self::context(tx, user, filestore)?;
            let mut list = |domain: &Json, fields: &[String], range| {
                let fields: Vec<&str> = fields.iter().map(String::as_str).collect();
                read::list(tx, context, wanted.company, domain, &fields, range)
            };
            let range = (wanted.offset, wanted.limit);
            let listed = list(&wanted.domain, &wanted.columns, range)?;
            let open = match wanted.open {
                Some(id) => {
                    // By the same condition, so that it is one of the list.
                    let mut one = wanted.domain.clone();
                    if let Json::Array(all) = &mut one {
                        all.push(serde_json::json!({ "tuple": ["id", "=", id] }));
                    }
                    Some(list(&one, &wanted.form, (0, 1))?)
                }
                None => None,
            };
            let open = open.filter(|one| !one.rows.is_empty());
            let buttons = match (&open, wanted.open) {
                (Some(_), Some(id)) if wanted.buttons => {
                    buttons::of(tx, context, wanted.company, id)?
                }
                _ => Vec::new(),
            };
            Ok(Some(Moves {
                companies,
                listed,
                open,
                buttons,
            }))
        })
        .await
    }

    /// The first company of the user.
    pub async fn home(&self, user: i32) -> Result<Option<i32>, Failed> {
        let all = self.turn(move |tx| read::companies(tx, user).map_err(|e| away(&e)));
        Ok(all.await?.first().map(|company| company.id))
    }

    pub async fn document(
        &self,
        user: i32,
        company: i32,
        id: i32,
        kind: Kind,
    ) -> Result<Option<Document>, Failed> {
        let filestore = self.filestore;
        self.turn(move |tx| {
            let companies = read::companies(tx, user).map_err(|e| away(&e))?;
            if !companies.iter().any(|c| c.id == company) {
                return Ok(None);
            }
            let context = Self::context(tx, user, filestore)?;
            Ok(read::document(tx, context, company, id, kind)?)
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use od_invoice::pay::{Field, Input};

    use super::*;

    /// The window after some changes, with this amount and currency.
    fn window(steps: &Steps, amount: &str, currency: i64) -> Payment {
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
        Payment {
            title: String::new(),
            entries: vec![
                field("amount", Input::Number(amount.to_owned())),
                field("currency_id", Input::One(vec![one(1), one(2)])),
            ],
            warning: None,
            confirm: String::new(),
            cancel: String::new(),
            steps: serde_json::to_string(steps).unwrap(),
        }
    }

    /// Odoo gives 119 of the first currency and 130 of the second, unless somebody
    /// asked for another amount last. It takes no amount above 1000.
    fn open(steps: Steps) -> Result<Option<Payment>, Failed> {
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
        match filled(&BTreeMap::from(sent), true, open) {
            Ok(Some(Filled::Pay(_))) => true,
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
}
