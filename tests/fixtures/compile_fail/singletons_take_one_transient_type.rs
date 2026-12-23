//! Two singletons list the same transient, so each receives its provider,
//! but each one's `new` takes the transient's own type.

use std::sync::Arc;

pub struct Clock;

impl Clock {
    pub fn new() -> Self {
        Self
    }
}

pub struct Shelf;

impl Shelf {
    pub fn new(_clock: Clock) -> Self {
        Self
    }
}

pub struct Rack;

impl Rack {
    pub fn new(_clock: Clock) -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Shop {
    #[transient]
    clock: Clock,

    #[singleton(deps = [clock])]
    shelf: Arc<Shelf>,

    #[singleton(deps = [clock])]
    rack: Arc<Rack>,
}

fn main() {}
