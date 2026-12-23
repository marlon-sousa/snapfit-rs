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
    fn build_greeting(inputs: DeskGreetingInputs<'_>) -> impl Display {
        &inputs.context.name
    }
}

pub fn read_after_the_guest_left(desk: &Desk, guest: Guest) -> String {
    let greeting = desk.get_greeting(&guest);
    drop(guest);
    greeting.to_string()
}

pub fn read_after_the_desk_left(desk: Desk, guest: &Guest) -> String {
    let greeting = desk.get_greeting(guest);
    drop(desk);
    greeting.to_string()
}

pub fn read_after_the_provider_left(desk: &Desk, guest: &Guest) -> String {
    let provider = desk.get_greeting_provider();
    let greeting = provider.get(guest);
    drop(provider);
    greeting.to_string()
}
