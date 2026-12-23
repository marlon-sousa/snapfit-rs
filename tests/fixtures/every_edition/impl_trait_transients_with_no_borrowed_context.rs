use std::fmt::Display;

use snapfit::container;

pub struct Guest {
    pub name: String,
}

#[container]
pub struct Desk {
    #[transient(context = Guest, build = factory)]
    owned: impl Display,

    #[transient(context = &'static Guest, build = factory)]
    lasting: impl Display,

    #[transient(build = factory)]
    alone: impl Display,
}

impl DeskFactories for Desk {
    fn build_owned(inputs: DeskOwnedInputs) -> impl Display {
        inputs.context.name
    }

    fn build_lasting(inputs: DeskLastingInputs) -> impl Display {
        &inputs.context.name
    }

    fn build_alone(_inputs: DeskAloneInputs) -> impl Display {
        "Welcome"
    }
}

pub fn read_owned(desk: Box<Desk>, guest: Guest) -> String {
    let value = desk.get_owned(guest);
    drop(desk);
    value.to_string()
}

pub fn read_lasting(desk: Box<Desk>, guest: &'static Guest) -> String {
    let value = desk.get_lasting(guest);
    drop(desk);
    value.to_string()
}

pub fn read_alone(desk: Box<Desk>) -> String {
    let value = desk.get_alone();
    drop(desk);
    value.to_string()
}
