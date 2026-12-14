//! A deprecated container before a type of the user's named like the
//! hidden alias snapfit writes for it, which rustc reports as a name
//! defined twice, at the user's type.

use std::sync::Arc;

#[derive(Default)]
pub struct Config;

#[snapfit::container(field_defaults(leaf_build = default))]
#[deprecated = "use Store"]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,
}

pub struct __SnapfitShop;
