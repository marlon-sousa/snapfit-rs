//! A singleton lists a transient, so it receives the transient's provider,
//! but its `new` takes the transient's own type.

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

#[snapfit::container]
pub struct Shop {
    #[transient]
    clock: Clock,

    #[singleton(deps = [clock])]
    shelf: Arc<Shelf>,
}

fn main() {}
