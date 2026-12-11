//! Two singletons list transients, so they receive their providers, but
//! their `new` take the transients' own types, one of them wrapped.

use std::sync::Arc;

pub struct Clock;

impl Clock {
    pub fn new() -> Self {
        Self
    }
}

pub struct Bell;

impl Bell {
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
    pub fn new(_bell: Arc<Bell>) -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Shop {
    #[transient]
    clock: Clock,

    #[transient]
    bell: Bell,

    #[singleton(deps = [clock])]
    shelf: Arc<Shelf>,

    #[singleton(deps = [bell])]
    rack: Arc<Rack>,
}

fn main() {}
