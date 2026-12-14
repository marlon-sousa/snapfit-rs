use std::sync::Arc;
use snapfit::container;
macro_rules! num { () => { u32 }; }
impl Iterator for Counter { type Item = u32; fn next(&mut self) -> Option<u32> { None } }
pub struct Card;
pub struct Counter;
pub struct CounterBuilder;
impl CounterBuilder { pub fn build(self) -> u64 { 1 } }
impl Counter { pub fn builder() -> CounterBuilder { CounterBuilder } }
impl Card { pub async fn new(_s: Arc<dyn Iterator<Item = u32>>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(implementation = Counter, build = builder)]
    src: Arc<dyn Iterator<Item = num!()>>,
    #[transient(async = true, deps = [src])]
    card: Card,
}
