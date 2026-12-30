//! Pages of an Odoo database, for whoever may see it.
//!
//! In the middle of a page are two halves, as in a mail program: on the left the
//! list of moves and the form of the one that is open, on the right its document.
//! The rail beside them has the ways from there: the invoice, the proforma, the
//! electronic invoice. The address says all of it, so a page has no script.
//!
//! What is behind each way is Odoo's own code, compiled ([`od_invoice`]). Nothing
//! is written. Which class somebody may read, with which fields and by which ways,
//! is one decision of ogar-rbac ([`rights`]); a way that is not shown has no answer
//! either. Which records they are is for Odoo's access rights and record rules to
//! say, for the user that the role reads as.

pub mod odoo;
pub mod pages;
pub mod rights;
mod server;
pub mod settings;
mod workers;

pub use server::app;
pub use settings::Settings;
