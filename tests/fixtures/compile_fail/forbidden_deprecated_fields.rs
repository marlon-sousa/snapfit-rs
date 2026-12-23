//! A crate that forbids `deprecated` and deprecates a singleton and two
//! transients: rustc refuses the allows snapfit writes for each, once, at
//! its `deprecated`.

#![forbid(deprecated)]

#[derive(Clone, Default)]
pub struct Config;

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Store {
    #[singleton]
    #[deprecated = "use the cart"]
    config: Config,
    #[transient]
    #[deprecated = "use the basket"]
    cart: Config,
    #[transient]
    #[deprecated]
    till: Config,
}
