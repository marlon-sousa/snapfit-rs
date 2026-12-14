//! A container and a singleton each marked `#[deprecated]` twice, which
//! rustc refuses on its own, with no error from snapfit.

use std::sync::Arc;

#[derive(Default)]
pub struct Config;

#[snapfit::container(field_defaults(leaf_build = default))]
#[deprecated = "use Store"]
#[deprecated = "use Store"]
pub struct Shop {
    #[singleton]
    #[deprecated]
    #[deprecated]
    config: Arc<Config>,
}
