#![allow(refining_impl_trait)]

use std::fmt::Display;

use snapfit::container;

pub struct Guest {
    pub name: String,
}

#[container]
pub struct Desk {
    #[transient(context = &Guest, build = factory)]
    greeting: impl Display,
}

impl DeskFactories for Desk {
    fn build_greeting(inputs: DeskGreetingInputs<'_>) -> String {
        inputs.context.name.clone()
    }
}

pub fn read_after_everyone_left(desk: Desk, guest: Guest) -> String {
    let greeting = desk.get_greeting(&guest);
    drop(guest);
    drop(desk);
    greeting.to_string()
}
