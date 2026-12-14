use std::sync::Arc;
use snapfit::container;
macro_rules! num { () => { u32 }; }
impl Iterator for Counter { type Item = u32; fn next(&mut self) -> Option<u32> { None } }
pub struct Counter;
impl Counter { pub fn new() -> u64 { 1 } }
pub struct Clock; impl Clock { pub async fn new() -> Self { Self } }
pub struct Card; impl Card { pub async fn new(_s: Arc<dyn Iterator<Item = u32>>, _c: Clock) -> Self { Self } }
#[container(concurrent_build = true)]
pub struct Shop {
    #[transient(implementation = Counter)]
    src: Arc<dyn Iterator<Item = num!()>>,
    #[transient(async = true)]
    clock: Clock,
    #[transient(async = true, deps = [src, clock])]
    card: Card,
}
