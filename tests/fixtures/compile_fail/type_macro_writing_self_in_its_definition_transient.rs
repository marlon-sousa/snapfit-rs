use std::marker::PhantomData;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
impl<T> Tag<T> { pub fn new() -> Self { Self(PhantomData) } }
macro_rules! tag_type { () => { Tag<Self> }; }
#[container]
pub struct Shop {
    #[transient]
    tag: tag_type!(),
}
