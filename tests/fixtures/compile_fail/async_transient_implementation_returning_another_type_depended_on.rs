use std::sync::Arc;
use snapfit::container;
pub struct Counter;
impl Counter { pub async fn new() -> u64 { 1 } }
impl Iterator for Counter { type Item = u32; fn next(&mut self) -> Option<u32> { None } }
pub struct Card;
impl Card { pub fn new(_s: Arc<dyn Iterator<Item = u32>>) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Arc<dyn Iterator<Item = u32>>, _c: Card) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(async = true, implementation = Counter)]
    src: Arc<dyn Iterator<Item = u32>>,
    #[transient(deps = [src])]
    card: Card,
    #[transient(deps = [src, card])]
    till: Till,
}
