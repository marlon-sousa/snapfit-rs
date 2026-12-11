use std::fmt::Display;
use snapfit::container;
#[derive(Debug)]
pub struct Closed;
impl std::fmt::Display for Closed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("closed") }
}
impl std::error::Error for Closed {}
pub fn make() -> Result<impl Display, Closed> {
    Ok(1_u32)
}
pub struct Card;
impl Card {
    pub async fn new(_greeting: impl Display) -> Self {
        Self
    }
}
#[container]
pub struct Shop {
    #[transient(fallible = true, build = constructor(make))]
    greeting: impl Display,
    #[transient(async = true, deps = [greeting])]
    card: Card,
}
