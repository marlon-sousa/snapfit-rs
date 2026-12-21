use std::marker::PhantomData;
use std::sync::Arc;
use snapfit::container;
pub trait Named {}
pub struct Tag<T>(PhantomData<T>);
impl<T> Named for Tag<T> {}
impl<T> Tag<T> { pub fn new() -> Self { Self(PhantomData) } }
macro_rules! tag_type { () => { Tag<Self> }; }
pub struct Card;
impl Card { pub fn new(_t: Arc<dyn Named>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(implementation = tag_type!())]
    tag: Arc<dyn Named>,
    #[transient(deps = [tag])]
    card: Card,
    #[transient(deps = [tag])]
    till: Card,
}
