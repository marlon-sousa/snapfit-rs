//! A container written by a `macro_rules!` that is given the transient's
//! type as `$t:ty`, whose singleton takes that type instead of its provider.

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

macro_rules! shop {
    ($clock:ty) => {
        #[snapfit::container]
        pub struct Shop {
            #[transient]
            clock: $clock,

            #[singleton(deps = [clock])]
            shelf: Arc<Shelf>,
        }
    };
}

shop!(Clock);

fn main() {}
