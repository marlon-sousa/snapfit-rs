use std::fmt::Display;
use snapfit::container;
pub struct Card;
impl Card {
    pub async fn new(_greeting: impl Display) -> Self {
        Self
    }
}
#[container]
pub struct Shop {
    #[transient(build = builder)]
    greeting: impl Display,
    #[transient(async = true, deps = [greeting])]
    card: Card,
}
