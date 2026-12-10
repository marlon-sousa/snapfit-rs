//! Dispatched traits that are deprecated, or hold deprecated methods or
//! associated types, or name a deprecated type the trait allows, written plain, raw, under a
//! `cfg_attr` and through a `macro_rules!`, which the dispatch types forward
//! without a warning of their own.

use std::sync::Arc;

#[deprecated = "use Size"]
pub struct OldSize;

#[snapfit::static_dispatch]
#[allow(deprecated)]
pub trait Named: Send + Sync {
    #[deprecated = "use name"]
    fn old_name(&self) -> String {
        String::new()
    }

    #[r#deprecated = "use name"]
    fn raw_name(&self) -> String {
        String::new()
    }

    #[cfg_attr(all(), deprecated = "use name")]
    fn spelled_name(&self) -> String {
        String::new()
    }

    #[cfg_attr(all(), cfg_attr(all(), deprecated))]
    fn nested_name(&self) -> String {
        String::new()
    }

    fn size(&self, _old: &OldSize) -> u8 {
        0
    }

    #[expect(deprecated)]
    fn old_size(&self) -> Option<OldSize> {
        None
    }

    fn name(&self) -> String;
}

#[snapfit::static_dispatch]
pub trait Store: Send + Sync {
    #[deprecated = "use Value"]
    type Item;

    #[cfg_attr(all(), deprecated = "use Value")]
    type Key;

    fn count(&self) -> usize;
}

#[snapfit::static_dispatch]
#[deprecated = "use Named"]
pub trait Labelled: Send + Sync {
    fn label(&self) -> String;
}

macro_rules! titled {
    ($deprecation:meta, $condition:meta) => {
        #[snapfit::static_dispatch]
        #[$deprecation]
        pub trait Titled: Send + Sync {
            #[$deprecation]
            fn title(&self) -> String;

            #[cfg_attr($condition, deprecated)]
            fn subtitle(&self) -> String {
                String::new()
            }
        }
    };
}

titled!(deprecated = "use Named", all());

#[derive(Default)]
pub struct Plain;

impl Named for Plain {
    fn name(&self) -> String {
        String::from("plain")
    }
}

#[allow(deprecated)]
impl Store for Plain {
    type Item = u8;
    type Key = u8;

    fn count(&self) -> usize {
        0
    }
}

#[allow(deprecated)]
impl Labelled for Plain {
    fn label(&self) -> String {
        String::from("plain")
    }
}

#[allow(deprecated)]
impl Titled for Plain {
    fn title(&self) -> String {
        String::from("plain")
    }
}

#[allow(deprecated)]
mod shop {
    use std::sync::Arc;

    use super::{Labelled, Named, Plain, Store, Titled};

    #[snapfit::container(field_defaults(leaf_build = default))]
    #[static_dispatch_for(Named as Names)]
    #[static_dispatch_for(Store as Stores)]
    #[static_dispatch_for(Labelled as Labels)]
    #[static_dispatch_for(Titled as Titles)]
    pub struct Shop {
        #[singleton(implementation = Plain)]
        pub names: Arc<Names>,

        #[singleton(implementation = Plain)]
        pub stores: Arc<Stores>,

        #[singleton(implementation = Plain)]
        pub labels: Arc<Labels>,

        #[singleton(implementation = Plain)]
        pub titles: Arc<Titles>,
    }
}

/// The name of the shop's implementation.
pub fn name() -> String {
    let shop = shop::Shop::new();
    let names: Arc<shop::Names> = shop.get_names();
    names.name()
}
