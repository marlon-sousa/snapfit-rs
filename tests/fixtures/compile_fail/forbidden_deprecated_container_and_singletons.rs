//! A crate that forbids `deprecated` and deprecates a container and two of
//! its singletons: rustc refuses each allow snapfit writes, at each
//! `deprecated`.

#![forbid(deprecated)]

#[snapfit::container(field_defaults(leaf_build = default))]
#[deprecated = "use Store"]
pub struct Shop {
    #[singleton]
    #[deprecated = "use the cart"]
    config: std::sync::Arc<Config>,
    #[singleton]
    #[deprecated]
    db: std::sync::Arc<Config>,
}

#[derive(Default)]
pub struct Config;
