use std::marker::PhantomData;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
impl<T> Default for Tag<T> { fn default() -> Self { Self(PhantomData) } }
macro_rules! tag_type { () => { Tag<Self> }; }
pub struct Card;
impl Card { pub fn new(_t: Tag<Shop>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(build = default)]
    tag: tag_type!(),
    #[transient(deps = [tag])]
    card: Card,
}
