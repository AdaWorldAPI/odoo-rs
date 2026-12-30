//! A session that is used again, as a process of Odoo uses its registry.
//!
//! Odoo works out once per process what follows from the registry, and what its cached
//! methods gave, and begins each request without a record. So does a thread that stays:
//! the session is kept with all of that and forgets every record. It is another one for
//! another user, company or day, when other addons are installed, and when Odoo says
//! that anything it caches changed ([`od_lanes::Kept`]).
//!
//! One in which something was changed, or that failed, is not used again.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use od_orm::database::{Database, Failure, Rows};
use ruff_python_polyfill::Date;

use crate::{Context, Session};

/// The stack of a thread that [`stays`]. Methods call each other deeply.
pub const STACK: usize = crate::server::STACK;

thread_local! {
    static STAYS: Cell<bool> = const { Cell::new(false) };
    static KEPT: RefCell<Option<(Of, Session)>> = const { RefCell::new(None) };
}

/// This thread stays for other pages and has [`STACK`]: what reads runs on it, and it
/// keeps a session.
pub fn stays() {
    STAYS.set(true);
}

pub(crate) fn is_one_that_stays() -> bool {
    STAYS.get()
}

/// Whose session it is and what it was worked out from.
#[derive(PartialEq)]
pub(crate) struct Of {
    pub(crate) user: i32,
    pub(crate) company: i32,
    pub(crate) today: Date,
    pub(crate) python_minor: u8,
    pub(crate) offline: bool,
    pub(crate) installed: BTreeSet<String>,
    /// What Odoo's signals were.
    pub(crate) said: String,
}

impl Of {
    pub(crate) fn new(
        context: Context,
        company: i32,
        installed: &BTreeSet<String>,
        said: String,
    ) -> Self {
        Self {
            user: context.user,
            company,
            today: context.today,
            python_minor: context.python_minor,
            offline: context.offline,
            installed: installed.clone(),
            said,
        }
    }
}

/// The kept session, if it is one of `of`, on this database.
pub(crate) fn take(of: &Of, database: &Rc<dyn Database>) -> Option<Session> {
    // What fails from here on leaves nothing behind.
    let (known, session) = KEPT.take()?;
    (known == *of && session.store.open_again(Rc::clone(database))).then_some(session)
}

pub(crate) fn keep(of: Of, session: Session) {
    // It holds the database no longer, and no record.
    if session.store.open_again(Rc::new(Nobody)) {
        KEPT.set(Some((of, session)));
    }
}

/// Between two pages there is no database.
struct Nobody;

impl Database for Nobody {
    fn query(&self, _: &str) -> Result<Rows, Failure> {
        Err(Failure {
            state: String::new(),
            message: "no page is made now".to_owned(),
        })
    }
}
