use std::sync::Arc;
use snapfit::container;
macro_rules! num { () => { u32 }; }
impl Iterator for Counter { type Item = u32; fn next(&mut self) -> Option<u32> { None } }
pub struct Card;
pub struct Counter;
impl Counter { pub fn new() -> u64 { 1 } }
pub struct Other;
impl Other { pub fn new() -> u8 { 1 } }
impl Iterator for Other { type Item = u32; fn next(&mut self) -> Option<u32> { None } }
impl Card { pub async fn new(_s: Arc<dyn Iterator<Item = u32>>, _t: Arc<dyn Iterator<Item = u32>>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(implementation = Counter)]
    src: Arc<dyn Iterator<Item = num!()>>,
    #[transient(implementation = Other)]
    other: Arc<dyn Iterator<Item = num!()>>,
    #[transient(async = true, deps = [src, other])]
    card: Card,
}
