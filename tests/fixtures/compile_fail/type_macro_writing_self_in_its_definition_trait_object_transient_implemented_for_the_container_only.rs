use std::marker::PhantomData;
use std::sync::Arc;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
pub trait Named<T>: Send + Sync {}
pub struct Plain;
impl Plain { pub fn new() -> Self { Self } }
impl Named<Tag<Shop>> for Plain {}
macro_rules! tag_type { () => { Tag<Self> }; }
pub struct Card;
impl Card { pub fn new(_t: Arc<dyn Named<Tag<Shop>>>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(implementation = Plain)]
    tag: Arc<dyn Named<tag_type!()>>,
    #[transient(deps = [tag])]
    card: Card,
}
