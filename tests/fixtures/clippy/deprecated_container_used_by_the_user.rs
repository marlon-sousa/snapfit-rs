//! A deprecated container that the user's own code builds, which warns
//! there, once, and nowhere in what snapfit writes.

use std::sync::Arc;

#[derive(Default)]
pub struct Config;

#[snapfit::container(field_defaults(leaf_build = default))]
#[deprecated = "use Store"]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,
}

/// The shop's config.
pub fn config() -> Arc<Config> {
    Shop::new().get_config()
}
