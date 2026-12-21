use snapfit::container;
pub trait HasTag { type Tag; }
#[derive(Default)]
pub struct Plain;
macro_rules! tag_type { () => { <Self as HasTag>::Tag }; }
#[container]
pub struct Shop {
    #[transient(build = default)]
    tag: tag_type!(),
}
impl HasTag for Shop { type Tag = Plain; }
