use std::sync::Arc;
use snapfit::container;
macro_rules! num { () => { u32 }; }
impl Iterator for Counter { type Item = u32; fn next(&mut self) -> Option<u32> { None } }
pub struct Counter;
impl Counter { pub fn new() -> u64 { 1 } }
pub struct Card; impl Card { pub async fn new(_s: u8) -> Self { Self } }
pub struct Till; impl Till { pub fn new(_s: Arc<dyn Iterator<Item = u32>>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(implementation = Counter)]
    src: Arc<dyn Iterator<Item = num!()>>,
    #[transient(async = true, deps = [src])]
    card: Card,
    #[transient(deps = [src])]
    till: Till,
}
