//! Odoo's own capability table, plugged into OGAR from this crate.
//!
//! OGAR keeps `commercial_document` (`0x0202`, Odoo's `account_move`) free of
//! capabilities in its central tables, because other consumers read it as
//! plain storage. Odoo's behaviour on it therefore lives here, not in OGAR:
//! this module owns the table, its executor name and its arm ledger, and the
//! consumer activates it with OGAR's `resolve_hotplug_with` (DT64:
//! `ogar_action_handler::dt64::register_consumer_table_activated`). Only this
//! consumer's resolution sees the table; everyone else still gets
//! `NoCapabilitiesFor(0x0202)`.
//!
//! The first and only row is `action_post`, the entry of the posting slice
//! (`action_post -> _post` at Odoo `9cd6f090`). It is name-only, like OGAR's
//! own ERP rows: the hot-plug join keys on capability name and subject
//! classid, and no effect facts are invented here.
//!
//! # The arm ledger is append-only
//!
//! [`ARMS`] assigns each identity a consumer arm in `0xF800..=0xFFFF`. A new
//! capability takes the next free arm; an existing pair is never renumbered or
//! removed, because the arm is the right half of the method's DT64 address.

use ogar_vocab::arm_ledger::ConsumerArms;
use ogar_vocab::capability_registry::{entries_from_actions, DomainTable};
use ogar_vocab::{ActionDef, ActionSubject, KausalSpec};

/// The executor name OGAR checks the table against.
pub const CONSUMER: &str = "od-ontology";

/// Every capability name in the table, in table order.
pub const ACTION_NAMES: &[&str] = &["action_post"];

/// The append-only arm ledger: `(identity, consumer arm)`.
pub const ARMS: &[(&str, u16)] = &[(
    "ogit-erp/commercial_document::action_def::action_post",
    0xF800,
)];

/// The table's [`ActionDef`]s, one per [`ACTION_NAMES`] entry. The subject is
/// OGAR's canonical name for `account_move`, so the capability row's classid
/// comes from OGAR's codebook rather than from a number written here.
#[must_use]
pub fn actions() -> Vec<ActionDef> {
    ACTION_NAMES
        .iter()
        .map(|&capability| {
            let object_class = "ogit-erp/commercial_document";
            let mut def = ActionDef::new(
                format!("{object_class}::action_def::{capability}"),
                capability,
                object_class,
            );
            def.default_subject = ActionSubject::User;
            // Invoked by the Odoo host as an external cause; the guards of
            // `_post` are not ported, so none is claimed here.
            def.kausal = Some(KausalSpec::External);
            def
        })
        .collect()
}

/// The `(capability, subject classid)` rows of [`actions`].
#[must_use]
pub fn entries() -> Vec<(String, u16)> {
    entries_from_actions(&actions())
}

/// The table this consumer brings to OGAR's hot-plug resolution.
#[must_use]
pub fn table() -> DomainTable {
    DomainTable {
        domain: "odoo",
        expected_executors: &[CONSUMER],
        entries,
        actions,
    }
}

/// [`ARMS`] as the ledger OGAR's DT64 registration takes.
#[must_use]
pub fn arms() -> ConsumerArms {
    ARMS.iter()
        .fold(ConsumerArms::new(), |arms, &(id, arm)| arms.with(id, arm))
}
