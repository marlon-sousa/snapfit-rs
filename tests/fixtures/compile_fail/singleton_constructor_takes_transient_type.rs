//! A singleton built by a named constructor lists a transient, so the
//! constructor receives the transient's provider, but it takes the
//! transient's own type.

use std::sync::Arc;

pub struct Clock;

impl Clock {
    pub fn new() -> Self {
        Self
    }
}

pub struct Shelf;

impl Shelf {
    pub fn open(_clock: Clock) -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Shop {
    #[transient]
    clock: Clock,

    #[singleton(deps = [clock], build = constructor(open))]
    shelf: Arc<Shelf>,
}

fn main() {}
