//! A crate that forbids `deprecated` and deprecates a singleton, which
//! snapfit writes and reads under an allow of `deprecated`, which the
//! forbid refuses.

#![forbid(deprecated)]

use std::sync::Arc;

#[derive(Default)]
pub struct Config;

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Store {
    #[singleton]
    #[deprecated = "use the cart"]
    config: Arc<Config>,
}
