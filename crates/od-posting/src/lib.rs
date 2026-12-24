//! `od-posting`: posts Odoo `account.move` drafts on `PostgreSQL`, writing the
//! rows Odoo writes.
//!
//! This is the hand-ported side of `od-ontology/specs/_post.md`: numbering,
//! the inalterability hash and the state change are one unit that no
//! declarative adapter can express. [`pg::post`] runs on Odoo's own schema, so
//! a Rust poster and an Odoo server can work on one database, and value parity
//! is a row comparison between the two.
//!
//! The invariants of the spec, and where they hold:
//!
//! - **One transaction.** The number, the hash and the state are written in
//!   one `BEGIN…COMMIT`, under a row lock on the journal. A failed post leaves
//!   no number behind, so a numbering has no gaps.
//! - **One chain per journal and sequence prefix.** The predecessor's hash is
//!   read under the same lock ([`integrity::Chain`]).
//! - **Byte-exact serialization.** [`integrity::canonical_json`] and
//!   [`integrity::float_repr`].
//! - **No change after hashing.** The host only ever writes to drafts.
//!
//! What the host does not implement it refuses by name
//! ([`PostError::Unsupported`]) before it writes anything. It does not write
//! Odoo's chatter (`mail_message`, `mail_tracking_value`).
//!
//! [`integrity`] and [`sequence`] have no database and no `account.move` in
//! them; another ledger can use both.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod integrity;
pub mod pg;
mod reference;
pub mod sequence;

pub use pg::{
    last_number, mark_gaps, payment_reference, post, post_within, unchecked_until, Context, Drafts,
    Guard, Near, PostError, Posted,
};
