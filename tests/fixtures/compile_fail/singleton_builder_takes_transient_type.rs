//! A singleton built by a builder lists a transient, so its setter receives
//! the transient's provider, but the setter takes the transient's own type.

use std::sync::Arc;

pub struct Clock;

impl Clock {
    pub fn new() -> Self {
        Self
    }
}

pub struct Shelf;

pub struct ShelfBuilder;

impl Shelf {
    pub fn builder() -> ShelfBuilder {
        ShelfBuilder
    }
}

impl ShelfBuilder {
    pub fn clock(self, _clock: Clock) -> Self {
        self
    }

    pub fn build(self) -> Shelf {
        Shelf
    }
}

#[snapfit::container]
pub struct Shop {
    #[transient]
    clock: Clock,

    #[singleton(deps = [clock], build = builder)]
    shelf: Arc<Shelf>,
}

fn main() {}
