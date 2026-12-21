use std::sync::Arc;
use snapfit::container;
pub trait Named<T> {}
pub trait HasTag { type Tag; }
pub struct Plain;
impl<T> Named<T> for Plain {}
impl Plain { pub fn new() -> Self { Self } }
macro_rules! tag_type { () => { <Self as HasTag>::Tag }; }
#[container]
pub struct Shop {
    #[transient(implementation = Plain)]
    tag: Arc<dyn Named<tag_type!()>>,
}
impl HasTag for Shop { type Tag = Plain; }
