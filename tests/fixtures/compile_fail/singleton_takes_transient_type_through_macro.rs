//! A container written by a `macro_rules!`, whose singleton lists a
//! transient the macro names, but whose `new` takes the transient's own
//! type instead of its provider.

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
    ($name:ident, $clock:ident) => {
        #[snapfit::container]
        pub struct $name {
            #[transient]
            $clock: Clock,

            #[singleton(deps = [$clock])]
            shelf: Arc<Shelf>,
        }
    };
}

shop!(Shop, ticker);

fn main() {}
