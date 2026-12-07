//! A bank whose transient tellers are built from the implementation each
//! field names: dispatched statically, by value or in an `Arc`, or held as a
//! trait object.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use cucumber::Parameter;
use snapfit::container;
use strum::EnumString;

static NEXT_TELLER: AtomicU32 = AtomicU32::new(1);

/// Who serves, as a scenario names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, Parameter)]
#[strum(serialize_all = "lowercase")]
#[param(name = "teller_kind", regex = "clerk|machine")]
pub enum TellerKind {
    Clerk,
    Machine,
}

#[snapfit::static_dispatch]
pub trait Teller {
    fn number(&self) -> u32;

    fn kind(&self) -> TellerKind;
}

pub struct Clerk {
    number: u32,
}

impl Clerk {
    pub fn new() -> Self {
        Self {
            number: NEXT_TELLER.fetch_add(1, Ordering::Relaxed),
        }
    }
}

pub struct Machine {
    number: u32,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            number: NEXT_TELLER.fetch_add(1, Ordering::Relaxed),
        }
    }
}

impl Teller for Clerk {
    fn number(&self) -> u32 {
        self.number
    }

    fn kind(&self) -> TellerKind {
        TellerKind::Clerk
    }
}

impl Teller for Machine {
    fn number(&self) -> u32 {
        self.number
    }

    fn kind(&self) -> TellerKind {
        TellerKind::Machine
    }
}

#[container]
#[static_dispatch_for(Teller as Tellers)]
pub struct Bank {
    #[transient(implementation = Clerk)]
    clerk: Tellers,

    #[transient(implementation = Machine, build = default)]
    machine: Arc<Tellers>,

    #[transient(implementation = Clerk)]
    dynamic: Arc<dyn Teller>,
}
