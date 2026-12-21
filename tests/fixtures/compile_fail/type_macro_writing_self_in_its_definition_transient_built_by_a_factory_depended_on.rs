use std::marker::PhantomData;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
impl<T> Tag<T> { pub fn new() -> Self { Self(PhantomData) } }
impl<T> Clone for Tag<T> { fn clone(&self) -> Self { Self(PhantomData) } }
pub fn make_tag<T>() -> Tag<T> { Tag(PhantomData) }
pub struct Card;
impl Card { pub fn new<T>(_t: Tag<T>) -> Self { Self } }
macro_rules! tag_type { () => { Tag<Self> }; }
#[container]
pub struct Shop {
    #[transient(build = factory)]
    tag: tag_type!(),
    #[transient(deps = [tag])]
    card: Card,
}
impl ShopFactories for Shop {
    fn build_tag(_inputs: ShopTagInputs) -> Tag<Shop> { Tag::new() }
}
pub fn read(s: &Shop) { let _: Tag<Shop> = s.get_tag(); let _ = s.get_card(); let _ = s.get_card_provider().get(); let _ = s.get_tag_provider().get(); }
