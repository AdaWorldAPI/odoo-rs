//! The database: what the pages ask of it, each in a transaction of its own that
//! is never committed.

use std::fmt;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use od_invoice::read::{self, Company, Document, Kind, Listed};
use od_invoice::{ActionError, Context};
use postgres::{IsolationLevel, NoTls, Transaction};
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
}

impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(what) => write!(f, "refused: {what}"),
            Self::Unsupported(what) => write!(f, "unsupported: {what}"),
            Self::Away => f.write_str("the database does not answer"),
        }
    }
}

impl From<ActionError> for Failed {
    fn from(e: ActionError) -> Self {
        match e {
            ActionError::Refused(e) => Self::Refused(e.message),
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

/// Which moves of which company, how many, and which one with all of its form.
pub struct Wanted {
    pub company: i32,
    pub domain: Json,
    pub columns: Vec<String>,
    pub offset: u32,
    pub limit: u32,
    pub open: Option<i32>,
    pub form: Vec<String>,
}

pub struct Moves {
    pub companies: Vec<Company>,
    pub listed: Listed,
    pub open: Option<Listed>,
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
        let (turns, config) = (Arc::clone(&self.turns), self.config.clone());
        let all = async move {
            let turn = turns.acquire_owned().await.map_err(|_| Failed::Away)?;
            let ran = tokio::task::spawn_blocking(move || {
                let _turn = turn;
                let mut client = config.connect(NoTls).map_err(|e| away(&e))?;
                let tx = client.build_transaction();
                let tx = tx.isolation_level(IsolationLevel::RepeatableRead).start();
                let mut tx = tx.map_err(|e| away(&e))?;
                tx.batch_execute(DEADLINES).map_err(|e| away(&e))?;
                let done = ask(&mut tx);
                // What was done to make a page is taken back.
                tx.rollback().map_err(|e| away(&e))?;
                done
            });
            ran.await.unwrap_or_else(|e| {
                eprintln!("od-web: {e}");
                Err(Failed::Away)
            })
        };
        let done = tokio::time::timeout(PATIENCE, all).await;
        done.unwrap_or(Err(Failed::Away))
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
            Ok(Some(Moves {
                companies,
                listed,
                open: open.filter(|one| !one.rows.is_empty()),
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
