//! A crate that forbids `deprecated` and deprecates a container, whose
//! items snapfit writes allow `deprecated`, which the forbid refuses.

#![forbid(deprecated)]

use std::sync::Arc;

#[derive(Default)]
pub struct Config;

#[snapfit::container(field_defaults(leaf_build = default))]
#[deprecated = "use Store"]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,
}
