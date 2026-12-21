use std::marker::PhantomData;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
pub struct TagBuilder<T>(PhantomData<T>);
impl<T> Tag<T> { pub fn builder() -> TagBuilder<T> { TagBuilder(PhantomData) } }
impl<T> TagBuilder<T> { pub fn build(self) -> Tag<T> { Tag(PhantomData) } }
macro_rules! tag_type { () => { Tag<Self> }; }
#[container]
pub struct Shop {
    #[transient(build = builder)]
    tag: tag_type!(),
}
