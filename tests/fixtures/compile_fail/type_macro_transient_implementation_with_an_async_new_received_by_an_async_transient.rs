use std::sync::Arc;
use snapfit::container;
macro_rules! num { () => { u32 }; }
impl Iterator for Counter { type Item = u32; fn next(&mut self) -> Option<u32> { None } }
pub struct Card;
pub struct Counter;
impl Counter { pub async fn new() -> Self { Counter } }
impl Card { pub async fn new(_s: Arc<dyn Iterator<Item = u32>>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(implementation = Counter)]
    src: Arc<dyn Iterator<Item = num!()>>,
    #[transient(async = true, deps = [src])]
    card: Card,
}
