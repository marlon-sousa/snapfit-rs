//! A singleton lists a transient, so it receives the transient's provider,
//! but its `new` asks for a trait only the transient's type implements.

use std::sync::Arc;

pub trait Tick {}

pub struct Clock;

impl Clock {
    pub fn new() -> Self {
        Self
    }
}

impl Tick for Clock {}

pub struct Shelf;

impl Shelf {
    pub fn new(_clock: impl Tick) -> Self {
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
