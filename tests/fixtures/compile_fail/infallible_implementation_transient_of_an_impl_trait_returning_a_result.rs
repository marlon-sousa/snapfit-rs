use std::fmt::Display;
use std::sync::Arc;
use snapfit::container;
pub struct Counter;
impl Counter {
    pub fn new() -> Result<Counter, std::io::Error> { Ok(Counter) }
}
impl Iterator for Counter { type Item = u32; fn next(&mut self) -> Option<u32> { None } }
pub struct Card;
impl Card { pub async fn new(_s: Arc<dyn Iterator<Item = impl Display>>) -> Self { Self } }

#[container]
pub struct Shop {
    #[transient(implementation = Counter)]
    src: Arc<dyn Iterator<Item = impl Display>>,
    #[transient(async = true, deps = [src])]
    card: Card,
}
