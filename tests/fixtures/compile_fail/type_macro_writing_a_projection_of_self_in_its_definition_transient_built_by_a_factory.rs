use snapfit::container;
pub trait HasTag { type Tag; }
pub struct Plain;
macro_rules! tag_type { () => { <Self as HasTag>::Tag }; }
#[container]
pub struct Shop {
    #[transient(build = factory)]
    tag: tag_type!(),
}
impl HasTag for Shop { type Tag = Plain; }
impl ShopFactories for Shop { fn build_tag(_i: ShopTagInputs) -> Plain { Plain } }
