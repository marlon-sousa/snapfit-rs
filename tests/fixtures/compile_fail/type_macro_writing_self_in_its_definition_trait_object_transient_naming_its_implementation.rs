use std::marker::PhantomData;
use std::sync::Arc;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
pub trait Named<T>: Send + Sync {}
pub struct Plain;
impl Plain { pub fn new() -> Self { Self } }
impl<T> Named<T> for Plain {}
macro_rules! tag_type { () => { Tag<Self> }; }
#[container]
pub struct Shop {
    #[transient(implementation = Plain)]
    tag: Arc<dyn Named<tag_type!()>>,
}
pub fn read(shop: &Shop) { let _b: Arc<dyn Named<Tag<Shop>>> = shop.get_tag_provider().get(); }
