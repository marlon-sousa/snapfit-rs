use std::fmt::Display;
use snapfit::container;
macro_rules! shown { () => { impl Display }; }
pub fn make() -> impl Display { 1_u32 }
pub struct Card;
impl Card { pub fn new(_g: impl Display) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(build = constructor(make))]
    greeting: shown!(),
    #[transient(deps = [greeting])]
    card: Card,
    #[transient(deps = [greeting])]
    till: Card,
}
