use std::marker::PhantomData;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
impl<T> Tag<T> { pub fn new() -> u32 { 1 } }
pub struct Card;
impl Card { pub fn new<T>(_t: Tag<T>) -> Self { Self } }
macro_rules! tag_type { ($t:ty) => { Tag<$t> }; }
#[container]
pub struct Shop {
    #[transient]
    tag: tag_type!(Self),
    #[transient(deps = [tag])]
    card: Card,
    #[transient(deps = [tag])]
    till: Card,
}
