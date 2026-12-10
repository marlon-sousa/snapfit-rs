//! A dispatched trait with a deprecated method, which the dispatch type
//! forwards without a warning of its own.

use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Named: Send + Sync {
    #[deprecated = "use name"]
    fn old_name(&self) -> String {
        String::new()
    }

    fn name(&self) -> String;
}

#[derive(Default)]
pub struct Plain;

impl Named for Plain {
    fn name(&self) -> String {
        String::from("plain")
    }
}

#[snapfit::container(field_defaults(leaf_build = default))]
#[static_dispatch_for(Named as Names)]
pub struct Shop {
    #[singleton(implementation = Plain)]
    names: Arc<Names>,
}

/// The name of the shop's implementation.
pub fn name() -> String {
    Shop::new().get_names().name()
}
