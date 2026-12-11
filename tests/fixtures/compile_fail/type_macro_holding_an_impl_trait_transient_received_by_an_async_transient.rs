use std::fmt::Display;
use snapfit::container;
macro_rules! boxed { ($t:ty) => { Box<$t> }; }
pub fn make() -> Box<impl Display> { Box::new(1_u32) }
pub struct Card;
impl Card { pub async fn new(_g: Box<impl Display>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(build = constructor(make))]
    greeting: boxed!(impl Display),
    #[transient(async = true, deps = [greeting])]
    card: Card,
}
