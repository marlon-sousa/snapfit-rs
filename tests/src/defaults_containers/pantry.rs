//! A pantry whose fields can all fail unless they say otherwise: a shelf
//! built by `Default`, which says `fallible = false`, a leaf built by the
//! container's `leaf_build = constructor(open)`, a singleton and a transient
//! that take the default, and a cellar whose leaf fails to open.

use std::sync::Arc;

use snapfit::container;

#[derive(Default)]
pub struct Shelf {
    pub jars: u32,
}

pub struct Ledger {
    pub opened_by: &'static str,
}

impl Ledger {
    pub fn open() -> Result<Self, String> {
        Ok(Self { opened_by: "open" })
    }
}

pub struct Stock {
    pub shelf: Arc<Shelf>,
    pub ledger: Arc<Ledger>,
}

impl Stock {
    pub fn new(shelf: Arc<Shelf>, ledger: Arc<Ledger>) -> Result<Self, String> {
        Ok(Self { shelf, ledger })
    }
}

pub struct Order {
    pub stock: Arc<Stock>,
}

impl Order {
    pub fn new(stock: Arc<Stock>) -> Result<Self, String> {
        Ok(Self { stock })
    }
}

#[container(field_defaults(leaf_build = constructor(open), fallible = true))]
pub struct Pantry {
    #[singleton(fallible = false, build = default)]
    shelf: Arc<Shelf>,

    #[singleton]
    ledger: Arc<Ledger>,

    #[singleton(deps = [shelf, ledger], build = constructor(new))]
    stock: Arc<Stock>,

    #[transient(deps = [stock], build = constructor(new))]
    order: Order,
}

pub struct DampLedger;

impl DampLedger {
    pub fn open() -> Result<Self, String> {
        Err("the cellar's ledger is too damp to open".to_string())
    }
}

#[container(field_defaults(leaf_build = constructor(open), fallible = true))]
pub struct Cellar {
    #[singleton]
    ledger: Arc<DampLedger>,
}
