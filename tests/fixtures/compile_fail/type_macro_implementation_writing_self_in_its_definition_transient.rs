use std::marker::PhantomData;
use std::sync::Arc;
use snapfit::container;
pub trait Named {}
pub struct Tag<T>(PhantomData<T>);
impl<T> Named for Tag<T> {}
impl<T> Tag<T> { pub fn new() -> Self { Self(PhantomData) } }
macro_rules! tag_type { () => { Tag<Self> }; }
#[container]
pub struct Shop {
    #[transient(implementation = tag_type!())]
    tag: Arc<dyn Named>,
}
