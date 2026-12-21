use std::marker::PhantomData;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
impl<T> Default for Tag<T> { fn default() -> Self { Self(PhantomData) } }
macro_rules! tag_type { () => { Tag<Self> }; }
#[container]
pub struct Shop {
    #[transient(build = default)]
    tag: tag_type!(),
}
pub fn check(shop: &Shop) { let _a: Tag<Shop> = shop.get_tag(); let _b: Tag<Shop> = shop.get_tag_provider().get(); }
