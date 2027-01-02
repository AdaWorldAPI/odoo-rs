//! What is done, by address: `ON :: DO`.
//!
//! A behaviour stands at a classid. The left half is the class it is done on,
//! which is the one that Odoo's port has for the model. The right half is its
//! arm, `F###`, and comes from a line of the ledger that `od-ontology` keeps,
//! which only ever grows. WHEN is not in the address: it is what calls it.
//!
//! What stands there is Odoo's method as it was compiled. A method that a model
//! has from `BaseModel` has one arm for all of them, and stands on each class
//! that does not override it. So `write` on a move is not `write` on a
//! currency, and neither can be reached from the other's class.
//!
//! A model without a classid has no behaviour here. Its methods are called by
//! their names, as those of the wizards.

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use ogar_vocab::ports::{OdooPort, PortSpec};
use ruff_python_polyfill::call::{Method, ANY_MODEL, GETTER};

/// The arms of this consumer.
const LEDGER: &str = include_str!("../../od-ontology/data/account_move.arms.tsv");

/// Where methods stand that a model has from `BaseModel`.
const BASE: &str = "base";

/// The identity under which the ledger has a method of `model`.
fn identity(model: &str, name: &str) -> String {
    format!("{}::action_def::{name}", model.replace('.', "_"))
}

/// The models that have a class.
pub fn models() -> impl Iterator<Item = &'static str> {
    OdooPort::aliases().iter().map(|(model, _)| *model)
}

/// The class of `model`, the left half of its behaviours.
fn on(model: &str) -> Option<u16> {
    OdooPort::class_id(model)
}

/// One that all models have, unless they override it.
fn inherited(method: &Method) -> bool {
    let base = od_generated::METHODS.iter();
    let mut base = base.take_while(|m| m.model == ANY_MODEL);
    base.any(|m| m.name == method.name && std::ptr::fn_addr_eq(m.f, method.f))
}

/// The methods that have a place: those of the models with a classid, without
/// the attributes, with the identity of each.
pub fn placed() -> impl Iterator<Item = (u16, String, &'static Method)> {
    od_generated::METHODS.iter().filter_map(|method| {
        let on = on(method.model)?;
        if method.name.ends_with(GETTER) || method.name.is_empty() {
            return None;
        }
        let of = if inherited(method) {
            BASE
        } else {
            method.model
        };
        Some((on, identity(of, method.name), method))
    })
}

type Arms = BTreeMap<&'static str, u16>;

fn arms() -> &'static Arms {
    static ARMS: OnceLock<Arms> = OnceLock::new();
    ARMS.get_or_init(|| {
        let line = |line: &'static str| {
            let (identity, arm) = line.split_once("\t0x")?;
            Some((identity, u16::from_str_radix(arm, 16).ok()?))
        };
        LEDGER.lines().filter_map(line).collect()
    })
}

/// The address of the method `name` of `model`.
#[must_use]
pub fn address(model: &str, name: &str) -> Option<u32> {
    static PLACES: OnceLock<HashMap<(&str, &str), u32>> = OnceLock::new();
    let places = PLACES.get_or_init(|| {
        let place = |(on, identity, m): (u16, String, &'static Method)| {
            Some(((m.model, m.name), at(on, *arms().get(&*identity)?)))
        };
        placed().filter_map(place).collect()
    });
    places.get(&(model, name)).copied()
}

fn at(on: u16, arm: u16) -> u32 {
    u32::from(on) << 16 | u32::from(arm)
}

/// The class that `address` is on is the one of `model`.
pub fn is_on(address: u32, model: &str) -> bool {
    on(model).is_some_and(|on| u32::from(on) == address >> 16)
}

/// The method that stands at `address`.
///
/// Two models can share a class, as a product and its template do. What both
/// have from `BaseModel` stands there once and is the same.
#[must_use]
pub fn method(address: u32) -> Option<&'static Method> {
    by_address().get(&address).copied()
}

fn by_address() -> &'static BTreeMap<u32, &'static Method> {
    static PLACES: OnceLock<BTreeMap<u32, &'static Method>> = OnceLock::new();
    PLACES.get_or_init(|| {
        let place = |(on, identity, method): (u16, String, _)| {
            Some((at(on, *arms().get(&*identity)?), method))
        };
        placed().filter_map(place).collect()
    })
}

/// Where the methods stand that an [`Action`](crate::Action) or a page
/// ([`read`](crate::read)) calls. The ledger
/// never gives an arm a second time, so these do not change.
pub mod at {
    pub const MOVE_CREATE: u32 = 0x0202_F8B1;
    pub const MOVE_WRITE: u32 = 0x0202_F8B2;
    pub const MOVE_UNLINK: u32 = 0x0202_F8B7;
    pub const MOVE_POST: u32 = 0x0202_F90A;
    pub const MOVE_DRAFT: u32 = 0x0202_F912;
    pub const MOVE_CANCEL: u32 = 0x0202_F91A;
    pub const MOVE_BUSINESS_DOC: u32 = 0x0202_F8F7;
    pub const MOVE_ASSIGN: u32 = 0x0202_F90D;
    pub const MOVE_REMOVE: u32 = 0x0202_F90E;
    pub const MOVE_ELECTRONIC: u32 = 0x0202_F940;
    pub const MOVE_SEARCH: u32 = 0x0202_FADD;
    pub const MOVE_NEEDS_XML: u32 = 0x0202_FD95;
    pub const PARTNER_FORMAT: u32 = 0x0204_FDA7;
    pub const LINE_RECONCILE: u32 = 0x0201_FA32;
    pub const LINE_UNRECONCILE: u32 = 0x0201_FA33;
    pub const PAYMENT_CANCEL: u32 = 0x0205_FA69;
    pub const PAYMENT_DRAFT: u32 = 0x0205_FA6A;
    pub const PAYMENT_POST: u32 = 0x0205_FA6B;
    pub const PAYMENT_REJECT: u32 = 0x0205_FA6C;
    pub const PAYMENT_VALIDATE: u32 = 0x0205_FA6D;
    pub const PAYMENT_CREATE: u32 = 0x0205_FA6F;
    pub const PAYMENT_UNLINK: u32 = 0x0205_FA71;
    pub const PAYMENT_WRITE: u32 = 0x0205_FA73;
}
