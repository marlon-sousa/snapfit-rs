use std::sync::Arc;
use snapfit::container;
macro_rules! num { () => { u32 }; }
impl Iterator for Counter { type Item = u32; fn next(&mut self) -> Option<u32> { None } }
pub struct Counter;
impl Counter { pub fn new() -> Result<u64, String> { Ok(1) } }
pub struct Card; impl Card { pub async fn new(_s: Arc<dyn Iterator<Item = u32>>) -> Result<Self, String> { Ok(Self) } }
#[container(field_defaults(fallible = true))]
pub struct Shop {
    #[transient(implementation = Counter)]
    src: Arc<dyn Iterator<Item = num!()>>,
    #[transient(async = true, deps = [src])]
    card: Card,
}
