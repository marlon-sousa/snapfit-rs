//! A deprecated singleton that the user's own code reads, which warns
//! there, once, and nowhere in what snapfit writes.

use std::sync::Arc;

#[derive(Default)]
pub struct Config;

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Store {
    #[singleton]
    #[deprecated = "use the cart"]
    pub config: Arc<Config>,
}

/// Whether nobody else holds the store's config.
pub fn unshared() -> bool {
    let store = Store::new();
    let read = &store.config;
    Arc::strong_count(read) == 1
}
