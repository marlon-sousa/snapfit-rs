use std::marker::PhantomData;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
impl Default for Tag<Shop> { fn default() -> Self { Self(PhantomData) } }
macro_rules! tag_type { () => { Tag<Self> }; }
#[container]
pub struct Shop {
    #[transient(build = default)]
    tag: tag_type!(),
}
