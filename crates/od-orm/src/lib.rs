//! The part of Odoo's ORM that compiled business methods run on.
//!
//! `ruff_python_lower` turns methods into Rust that asks a
//! [`Host`](ruff_python_polyfill::Host) for data. [`Store`] is that host:
//! records in memory which follow what Odoo's registry declares of their
//! fields ([`Registry`]).

mod columns;
pub mod database;
mod names;
mod registry;
mod store;
mod triggers;

pub use registry::{Field, Registry};
pub use store::{Answer, Clean, Function, Setup, Store, Texts};
pub use triggers::Triggers;
