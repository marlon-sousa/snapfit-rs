use std::fmt::Display;
use snapfit::container;
macro_rules! num {
    () => { u32 };
}
pub struct Pair<A, B>(A, B);
pub fn make() -> Pair<impl Display, num!()> {
    Pair(1_u32, 2)
}
pub struct Card;
impl Card {
    pub async fn new(_pair: Pair<impl Display, u32>) -> Self {
        Self
    }
}
#[container]
pub struct Shop {
    #[transient(build = constructor(make))]
    pair: Pair<impl Display, num!()>,
    #[transient(async = true, deps = [pair])]
    card: Card,
}
