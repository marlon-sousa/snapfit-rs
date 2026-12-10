use std::fmt::Display;
use snapfit::container;
pub fn make() -> impl Display {
    1_u32
}
pub struct Card;
impl Card {
    pub fn new(_greeting: impl Display) -> Self {
        Self
    }
}
#[container]
pub struct Shop {
    #[transient(build = constructor(make))]
    greeting: impl Display,
    #[transient(deps = [greeting])]
    card: Card,
}
