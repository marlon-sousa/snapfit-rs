use std::fmt::Display;
use std::sync::Arc;
use snapfit::container;
pub struct Counter;
impl Iterator for Counter { type Item = u8; fn next(&mut self) -> Option<u8> { None } }
impl Counter { pub async fn new() -> u64 { 1 } }
pub struct Tally;
impl Tally { pub fn new(_s: Arc<dyn Iterator<Item = impl Display>>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(async = true, implementation = Counter)]
    src: Arc<dyn Iterator<Item = impl Display>>,
    #[transient(deps = [src])]
    tally: Tally,
}
