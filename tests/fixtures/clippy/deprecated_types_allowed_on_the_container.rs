//! Containers that allow `deprecated`, above or below `#[container]`, under
//! a `cfg_attr` that holds, or through an `expect`, and whose fields name
//! deprecated types in every place snapfit writes them, though no field
//! allows anything. Nothing warns.

use std::fmt;
use std::sync::Arc;

use snapfit::container;

#[deprecated = "use New"]
#[derive(Default)]
pub struct Old;

#[deprecated = "use New"]
#[derive(Debug)]
pub struct Jammed;

#[allow(deprecated)]
impl fmt::Display for Jammed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("jammed")
    }
}

#[allow(deprecated)]
impl std::error::Error for Jammed {}

#[allow(deprecated)]
impl Old {
    #[deprecated = "use New::open"]
    pub fn open() -> Self {
        Self
    }

    pub fn tried() -> Result<Self, Jammed> {
        Ok(Self)
    }

    pub fn with(_context: Self) -> Self {
        Self
    }

    pub async fn later() -> Self {
        Self
    }

    pub async fn tried_later() -> Result<Self, Jammed> {
        Ok(Self)
    }
}

/// Built from deprecated values, and not deprecated itself.
pub struct User;

#[allow(deprecated)]
impl User {
    pub fn new(_old: Arc<Old>, _fresh: Old) -> Self {
        Self
    }

    pub fn provided<P>(_old: Arc<Old>, _provider: P) -> Self {
        Self
    }

    pub fn alone(_old: Arc<Old>) -> Self {
        Self
    }

    pub async fn joined(_first: Old, _second: Old) -> Self {
        Self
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

macro_rules! old_type {
    () => {
        Old
    };
}

#[deprecated = "use New"]
pub struct Older;

#[allow(deprecated)]
impl Named for Older {
    fn name(&self) -> u8 {
        1
    }
}

#[container]
#[allow(deprecated)]
pub struct Shop {
    #[singleton(build = default)]
    old: Arc<Old>,
    #[singleton(build = constructor(open))]
    opened: Arc<Old>,
    #[transient(build = default)]
    fresh: Old,
    #[transient(build = constructor(open))]
    spelled: old_type!(),
    #[transient(build = factory)]
    made: Old,
    #[transient(build = constructor(tried), fallible = true, error = Jammed)]
    tried: Old,
    #[transient(build = factory, context = Old)]
    given: Old,
    #[transient(deps = [given], build = constructor(with), context = Old)]
    passed: Old,
    #[transient(deps = [old, fresh])]
    user: User,
    #[transient(deps = [old, fresh], build = factory)]
    made_user: User,
    #[singleton(deps = [old, fresh], build = constructor(provided))]
    holder: Arc<User>,
}

#[allow(deprecated)]
impl ShopFactories for Shop {
    fn build_made(_inputs: ShopMadeInputs) -> Old {
        Old
    }

    fn build_given(inputs: ShopGivenInputs) -> Old {
        inputs.context
    }

    fn build_made_user(_inputs: ShopMadeUserInputs) -> User {
        User
    }
}

#[allow(deprecated)]
#[container(concurrent_build = true)]
pub struct Stall {
    #[singleton(build = constructor(later), async = true)]
    old: Arc<Old>,
    #[singleton(build = constructor(tried), fallible = true)]
    tried: Arc<Old>,
    #[transient(build = constructor(tried_later), async = true, fallible = true)]
    first: Old,
    #[transient(build = constructor(tried_later), async = true, fallible = true)]
    second: Old,
    #[transient(deps = [first, second], build = constructor(joined), async = true)]
    pair: User,
    #[singleton(deps = [old], build = constructor(alone))]
    user: Arc<User>,
}

#[container]
#[static_dispatch_for(Named as Names)]
#[extend_static_dispatch(Names, [Older])]
#[cfg_attr(all(), allow(deprecated))]
pub struct Desk {
    #[singleton(implementation = Old, build = default)]
    named: Arc<Names>,
    #[transient(implementation = self::Old, build = default)]
    fresh: Names,
    #[transient(build = factory, implementations = [Old])]
    made: Names,
}

#[allow(deprecated)]
impl DeskFactories for Desk {
    fn build_made(_inputs: DeskMadeInputs) -> Names {
        Names::of(Old)
    }
}

#[container]
#[expect(deprecated)]
pub struct Shelf {
    #[singleton(build = default)]
    old: Arc<Old>,
}

/// Deprecated and holding a deprecated type, each quieted on its own.
#[container]
#[deprecated = "use Shelf"]
#[allow(deprecated)]
pub struct Attic {
    #[singleton(build = default)]
    #[deprecated = "use the shelf"]
    old: Arc<Old>,
    #[transient(build = default)]
    #[deprecated = "use the shelf"]
    fresh: Old,
}
