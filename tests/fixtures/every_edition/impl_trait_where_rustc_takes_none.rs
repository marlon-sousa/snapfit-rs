use std::fmt::Display;
use std::ops::Add;

use snapfit::container;

pub struct Guest {
    pub name: String,
}

#[container]
pub struct Desk {
    #[transient(context = &Guest, build = factory)]
    greeter: impl Fn(u8) -> impl Display,

    #[transient(context = &Guest, build = factory)]
    maker: fn() -> impl Display,

    #[transient(context = &Guest, build = factory)]
    motto: <impl Display as ToOwned>::Owned,

    #[transient(context = &Guest, build = factory)]
    total: <u8 as Add<impl Display>>::Output,

    #[transient(context = &Guest, build = factory)]
    digits: [u8; std::mem::size_of::<impl Display>()],

    #[transient(context = &Guest, build = factory)]
    letter: Vec<impl Display>::Item,
}

impl DeskFactories for Desk {
    fn build_greeter(_inputs: DeskGreeterInputs<'_>) -> impl Fn(u8) -> String {
        |count| count.to_string()
    }

    fn build_maker(_inputs: DeskMakerInputs<'_>) -> fn() -> String {
        String::new
    }

    fn build_motto(_inputs: DeskMottoInputs<'_>) -> String {
        String::new()
    }

    fn build_total(_inputs: DeskTotalInputs<'_>) -> u8 {
        1
    }

    fn build_digits(_inputs: DeskDigitsInputs<'_>) -> [u8; 24] {
        [0; 24]
    }

    fn build_letter(_inputs: DeskLetterInputs<'_>) -> char {
        'a'
    }
}
