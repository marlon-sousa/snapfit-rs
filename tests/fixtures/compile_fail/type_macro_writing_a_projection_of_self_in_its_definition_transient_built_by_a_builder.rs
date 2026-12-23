use snapfit::container;
pub trait HasTag { type Tag; }
pub struct Plain;
pub struct PlainBuilder;
impl Plain { pub fn start() -> PlainBuilder { PlainBuilder } }
impl PlainBuilder { pub fn done(self) -> Plain { Plain } }
macro_rules! tag_type { () => { <Self as HasTag>::Tag }; }
#[container]
pub struct Shop {
    #[transient(build = builder(start = start, finish = done))]
    tag: tag_type!(),
}
impl HasTag for Shop { type Tag = Plain; }
