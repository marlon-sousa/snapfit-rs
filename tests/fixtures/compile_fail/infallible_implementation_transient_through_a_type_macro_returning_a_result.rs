use std::sync::Arc;
use snapfit::container;
macro_rules! num { () => { u32 }; }
pub struct Counter;
impl Counter {
    pub fn new() -> Result<Counter, std::io::Error> { Ok(Counter) }
}
impl Iterator for Counter { type Item = u32; fn next(&mut self) -> Option<u32> { None } }
pub struct Till;
impl Till { pub fn new(_s: Arc<dyn Iterator<Item = u32>>) -> Self { Self } }
pub struct Card;
impl Card { pub async fn new(_s: Arc<dyn Iterator<Item = u32>>) -> Self { Self } }

#[container]
pub struct Shop {
    #[transient(implementation = Counter)]
    src: Arc<dyn Iterator<Item = num!()>>,
    #[transient(deps = [src])]
    till: Till,
    #[transient(async = true, deps = [src])]
    card: Card,
}
