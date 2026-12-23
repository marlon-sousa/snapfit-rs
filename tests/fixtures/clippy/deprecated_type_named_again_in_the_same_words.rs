//! Containers that name a deprecated type for their dispatched type several
//! times in the same words, and allow nothing: a field warns when its value
//! is built from the type, and otherwise only the first naming does.

use std::sync::Arc;

use snapfit::container;

#[deprecated]
#[derive(Default)]
pub struct Old;

#[snapfit::static_dispatch]
pub trait Named: Send + Sync {
    fn name(&self) -> u8;
}

#[allow(deprecated)]
impl Named for Old {
    fn name(&self) -> u8 {
        0
    }
}

#[container]
#[static_dispatch_for(Named as Names)]
#[extend_static_dispatch(Names, [Old])]
pub struct Shop {
    #[singleton(implementation = Old, build = default)]
    first: Arc<Names>,
    #[singleton(implementation = Old, build = default)]
    second: Arc<Names>,
}

#[container]
#[static_dispatch_for(Named as Listed)]
#[extend_static_dispatch(Listed, [Old])]
pub struct Store {
    #[singleton(build = factory, implementations = [Old])]
    first: Arc<Listed>,
    #[singleton(build = factory, implementations = [Old])]
    second: Arc<Listed>,
}

#[allow(deprecated)]
impl StoreFactories for Store {
    fn build_first(_inputs: StoreFirstInputs) -> Arc<Listed> {
        Arc::new(Listed::of(Old))
    }

    fn build_second(_inputs: StoreSecondInputs) -> Arc<Listed> {
        Arc::new(Listed::of(Old))
    }
}
