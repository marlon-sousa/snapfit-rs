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

/// Whether the store's config is shared.
pub fn shared() -> bool {
    let store = Store::new();
    let config = store.get_config();
    let read = &store.config;
    Arc::ptr_eq(&config, read)
}
