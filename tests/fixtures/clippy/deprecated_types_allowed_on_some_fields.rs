//! Containers where one field allows a deprecated type and another does not,
//! two in the same words among them: each field that allows nothing, and the
//! container's own list, still warns, once, at the type it names, also where
//! what snapfit writes for another field, or for the dispatched type both
//! hold, names it too. A `deny` or a `warn` on a field reaches no type of a
//! field it depends on.

use std::sync::Arc;

use snapfit::container;

#[deprecated]
#[derive(Default)]
pub struct Old;

#[deprecated]
#[derive(Default)]
pub struct Older;

pub struct User;

#[allow(deprecated)]
impl User {
    pub fn new(_old: Old, _older: Older) -> Self {
        Self
    }
}

pub struct Counter;

#[allow(deprecated)]
impl Counter {
    pub fn new(_old: Arc<Old>) -> Self {
        Self
    }
}

#[deprecated]
#[derive(Debug)]
pub struct Jammed;

#[allow(deprecated)]
impl std::fmt::Display for Jammed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("jammed")
    }
}

#[allow(deprecated)]
impl std::error::Error for Jammed {}

pub struct Drawer;

#[allow(deprecated)]
impl Drawer {
    pub fn open() -> Result<Self, Jammed> {
        Ok(Self)
    }
}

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

#[allow(deprecated)]
impl Named for Older {
    fn name(&self) -> u8 {
        1
    }
}

#[container]
pub struct Shop {
    #[singleton(build = default)]
    #[allow(deprecated)]
    old: Arc<Old>,
    #[singleton(build = default)]
    kept: Arc<Older>,
    #[transient(build = default)]
    #[allow(deprecated)]
    fresh: Old,
    #[transient(build = default)]
    older: Older,
    #[transient(deps = [fresh, older])]
    #[allow(deprecated)]
    user: User,
}

#[container]
#[static_dispatch_for(Named as Names)]
pub struct Desk {
    #[singleton(build = factory, implementations = [Old, Older])]
    #[allow(deprecated)]
    first: Arc<Names>,
    #[singleton(build = factory, implementations = [self::Older])]
    second: Arc<Names>,
}

#[allow(deprecated)]
impl DeskFactories for Desk {
    fn build_first(_inputs: DeskFirstInputs) -> Arc<Names> {
        Arc::new(Names::of(Old))
    }

    fn build_second(_inputs: DeskSecondInputs) -> Arc<Names> {
        Arc::new(Names::of(Older))
    }
}

#[container]
#[static_dispatch_for(Named as Counters)]
#[extend_static_dispatch(Counters, [Older])]
pub struct Till {
    #[singleton(build = factory, implementations = [Old, Older])]
    #[allow(deprecated)]
    first: Arc<Counters>,
    #[singleton(build = factory, implementations = [Old])]
    second: Arc<Counters>,
}

#[allow(deprecated)]
impl TillFactories for Till {
    fn build_first(_inputs: TillFirstInputs) -> Arc<Counters> {
        Arc::new(Counters::of(Old))
    }

    fn build_second(_inputs: TillSecondInputs) -> Arc<Counters> {
        Arc::new(Counters::of(Older))
    }
}

#[container]
pub struct Safe {
    #[transient(fallible = true, build = constructor(open), error = Jammed)]
    #[allow(deprecated)]
    first: Drawer,
    #[transient(fallible = true, build = constructor(open), error = Jammed)]
    second: Drawer,
}

#[container]
pub struct Stall {
    #[singleton(build = default)]
    old: Arc<Old>,
    #[singleton(deps = [old])]
    #[deny(deprecated)]
    counter: Arc<Counter>,
    #[transient(deps = [old])]
    #[deny(deprecated)]
    spare: Counter,
}

#[container]
#[allow(deprecated)]
pub struct Quiet {
    #[singleton(build = default)]
    old: Arc<Old>,
    #[singleton(deps = [old])]
    #[warn(deprecated)]
    counter: Arc<Counter>,
}
