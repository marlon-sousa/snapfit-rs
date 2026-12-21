use std::marker::PhantomData;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
pub struct TagBuilder<T>(PhantomData<T>);
impl<T> Tag<T> { pub fn start() -> TagBuilder<T> { TagBuilder(PhantomData) } }
impl<T> TagBuilder<T> { pub fn done(self) -> Tag<T> { Tag(PhantomData) } }
pub struct Card;
impl Card { pub fn new<T>(_t: Tag<T>) -> Self { Self } }
macro_rules! tag_type { () => { Tag<Self> }; }
#[container]
pub struct Shop {
    #[transient(build = builder(start = start, finish = done))]
    tag: tag_type!(),
    #[transient(deps = [tag])]
    card: Card,
}
pub fn read(s: &Shop) { let _: Tag<Shop> = s.get_tag(); let _ = s.get_card(); }
