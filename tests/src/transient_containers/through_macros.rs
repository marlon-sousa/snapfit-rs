//! A kiosk whose transients are typed through type macros: a pass, whose
//! own type a macro writes, a vault, whose implementation a macro writes,
//! and a visit that receives both, each built afresh on every get.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use snapfit::container;

static NEXT_PASS: AtomicU32 = AtomicU32::new(1);

pub struct Pass {
    pub number: u32,
}

impl Pass {
    pub fn new() -> Self {
        Self {
            number: NEXT_PASS.fetch_add(1, Ordering::Relaxed),
        }
    }
}

pub trait Vault: Send + Sync {
    fn name(&self) -> &'static str;
}

pub struct RemoteVault;

impl RemoteVault {
    pub fn new() -> Self {
        Self
    }
}

impl Vault for RemoteVault {
    fn name(&self) -> &'static str {
        "remote"
    }
}

pub struct Visit {
    pub pass: Pass,
    pub vault: Arc<dyn Vault>,
}

impl Visit {
    pub fn new(pass: Pass, vault: Arc<dyn Vault>) -> Self {
        Self { pass, vault }
    }
}

macro_rules! pass_type {
    () => {
        Pass
    };
}

macro_rules! remote {
    () => {
        RemoteVault
    };
}

#[container]
pub struct Kiosk {
    #[transient]
    pass: pass_type!(),

    #[transient(implementation = remote!())]
    vault: Arc<dyn Vault>,

    #[transient(deps = [pass, vault])]
    visit: Visit,
}
