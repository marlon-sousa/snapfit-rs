use snapfit::container;

pub struct Guest {
    pub name: String,
}

#[container]
pub struct Desk {
    #[transient(context = &Guest, build = factory)]
    greeting: impl std::fmt::Display,

    #[transient(context = &Guest, build = factory)]
    letters: impl Iterator<Item = u8>,
}

impl DeskFactories for Desk {
    fn build_greeting(inputs: DeskGreetingInputs<'_>) -> impl std::fmt::Display {
        &inputs.context.name
    }

    fn build_letters(inputs: DeskLettersInputs<'_>) -> impl Iterator<Item = u8> {
        inputs.context.name.bytes()
    }
}

pub fn read_greeting_after_the_guest_left(desk: &Desk, guest: Guest) -> String {
    let greeting = desk.get_greeting(&guest);
    drop(guest);
    greeting.to_string()
}

pub fn read_letters_after_the_guest_left(desk: &Desk, guest: Guest) -> usize {
    let letters = desk.get_letters(&guest);
    drop(guest);
    letters.count()
}
