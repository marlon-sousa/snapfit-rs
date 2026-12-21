use snapfit::container;
pub trait HasTag { type Tag; }
pub struct Plain;
impl Plain { pub fn make() -> Self { Self } }
macro_rules! tag_type { () => { <Self as HasTag>::Tag }; }
#[container]
pub struct Shop {
    #[transient(build = constructor(make))]
    tag: tag_type!(),
}
impl HasTag for Shop { type Tag = Plain; }
