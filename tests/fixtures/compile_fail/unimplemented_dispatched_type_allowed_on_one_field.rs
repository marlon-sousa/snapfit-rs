//! A type that does not implement the trait its container dispatches, named
//! by three fields and by the container's own list, the first of which allows
//! a lint: one mistake, which rustc reports once.

use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Named: Send + Sync {
    fn name(&self) -> u8;
}

#[derive(Default)]
pub struct Bad;

#[snapfit::container]
#[static_dispatch_for(Named as Names)]
#[extend_static_dispatch(Names, [Bad])]
pub struct Shop {
    #[singleton(implementation = Bad, build = default)]
    #[allow(deprecated)]
    first: Arc<Names>,
    #[singleton(implementation = Bad, build = default)]
    second: Arc<Names>,
    #[singleton(implementation = self::Bad, build = default)]
    third: Arc<Names>,
}
