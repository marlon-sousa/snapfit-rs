use std::marker::PhantomData;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
impl<T> Clone for Tag<T> { fn clone(&self) -> Self { Self(PhantomData) } }
impl<T> Tag<T> { pub fn new() -> Self { Self(PhantomData) } }
macro_rules! tag_type { () => { Tag<Self> }; }
pub struct Card;
impl Card { pub fn new(_t: Tag<Shop>) -> Self { Self } }
#[container]
pub struct Shop {
    #[singleton]
    tag: tag_type!(),
    #[transient(deps = [tag])]
    card: Card,
}
