use std::sync::Arc;
use snapfit::container;
pub trait Named {}
pub trait HasTag { type Tag; }
pub struct Plain;
impl Named for Plain {}
impl Plain { pub fn new() -> Self { Self } }
macro_rules! tag_type { () => { <Self as HasTag>::Tag }; }
#[container]
pub struct Shop {
    #[transient(implementation = tag_type!())]
    tag: Arc<dyn Named>,
}
impl HasTag for Shop { type Tag = Plain; }
