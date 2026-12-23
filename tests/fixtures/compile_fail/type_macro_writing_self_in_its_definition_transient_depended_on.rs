use std::marker::PhantomData;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
impl<T> Tag<T> { pub fn new() -> Self { Self(PhantomData) } }
pub struct Card;
impl Card { pub fn new<T>(_t: Tag<T>) -> Self { Self } }
macro_rules! tag_type { () => { Tag<Self> }; }
#[container]
pub struct Shop {
    #[transient]
    tag: tag_type!(),
    #[transient(deps = [tag])]
    card: Card,
}
pub fn read(s: &Shop) { let _: Tag<Shop> = s.get_tag(); let _ = s.get_card(); let _ = s.get_card_provider().get(); }
