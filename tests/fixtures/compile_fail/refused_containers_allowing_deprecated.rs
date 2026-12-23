//! Containers with a mistake that allow `deprecated`, on themselves or on a
//! field, and dispatch a deprecated type. The mistake is a field's setting, a
//! second attribute or a planned setting. snapfit reports each alone, since
//! the alias of the dispatched type it still writes keeps the allows.

use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Store {
    fn name(&self) -> &'static str;
}

#[deprecated]
#[derive(Default)]
pub struct Pg;

#[allow(deprecated)]
impl Store for Pg {
    fn name(&self) -> &'static str {
        "pg"
    }
}

#[snapfit::container]
#[static_dispatch_for(Store as Stores)]
#[allow(deprecated)]
pub struct Depot {
    #[singleton(implementation = Pg, build = default)]
    store: Arc<Stores>,
    #[singleton(bogus = 1)]
    other: u8,
}

#[snapfit::container]
#[static_dispatch_for(Store as Shelves)]
pub struct Attic {
    #[singleton(implementation = Pg, build = default)]
    #[allow(deprecated)]
    store: Arc<Shelves>,
    #[singleton(bogus = 1)]
    other: u8,
}

#[snapfit::container]
#[snapfit::container]
#[static_dispatch_for(Store as Racks)]
#[allow(deprecated)]
pub struct Barn {
    #[singleton(implementation = Pg, build = default)]
    store: Arc<Racks>,
}

#[snapfit::container(introspection = true)]
#[static_dispatch_for(Store as Bins)]
#[deprecated]
#[allow(deprecated)]
pub struct Shed {
    #[singleton(implementation = Pg, build = default)]
    store: Arc<Bins>,
}
