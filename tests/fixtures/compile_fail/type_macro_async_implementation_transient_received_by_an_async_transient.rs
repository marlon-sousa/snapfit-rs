use std::sync::Arc;
use snapfit::container;
macro_rules! num { () => { u32 }; }
pub struct Counter;
impl Iterator for Counter { type Item = u32; fn next(&mut self) -> Option<u32> { None } }
impl Counter { pub async fn new() -> u64 { 1 } }
pub struct Card;
impl Card { pub async fn new(_s: Arc<dyn Iterator<Item = u32>>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(async = true, implementation = Counter)]
    src: Arc<dyn Iterator<Item = num!()>>,
    #[transient(deps = [src], async = true)]
    card: Card,
}
