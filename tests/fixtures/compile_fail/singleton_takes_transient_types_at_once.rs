//! A singleton built by a named constructor lists two transients, so it
//! receives both providers, but the constructor takes their own types.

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
    pub fn open(_clock: Clock, _bell: &Bell) -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Shop {
    #[transient]
    clock: Clock,

    #[transient]
    bell: Bell,

    #[singleton(deps = [clock, bell], build = constructor(open))]
    shelf: Arc<Shelf>,
}

fn main() {}
