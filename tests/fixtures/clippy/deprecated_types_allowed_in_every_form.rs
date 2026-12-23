//! Allows written in every form: through a `macro_rules!`, raw, with a
//! reason, as an `expect`, on both the container and its fields, and under
//! nested `cfg_attr`s; on a container that also forbids lints snapfit's own
//! items allow; and on what builds through a builder, takes an owned context
//! that two dependencies receive or a borrowed one, or names a deprecated
//! trait. Nothing warns.

use std::sync::Arc;

use snapfit::container;

#[deprecated]
#[derive(Default, Clone)]
pub struct Old;

#[deprecated]
pub struct OldBuilder;

#[allow(deprecated)]
impl OldBuilder {
    pub fn build(self) -> Old {
        Old
    }
}

#[allow(deprecated)]
impl Old {
    pub fn builder() -> OldBuilder {
        OldBuilder
    }
}

pub struct User;

#[allow(deprecated)]
impl User {
    pub fn new(_old: Arc<Old>) -> Self {
        Self
    }

    pub fn pair(_first: Old, _second: Old) -> Self {
        Self
    }
}

#[deprecated]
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

#[derive(Default)]
struct Mine;

#[allow(deprecated)]
impl Named for Mine {
    fn name(&self) -> u8 {
        1
    }
}

macro_rules! shop {
    ($(#[$container:meta])*; $(#[$field:meta])*; $level:ident) => {
        #[snapfit::container]
        $(#[$container])*
        pub struct Shop {
            #[singleton(build = default)]
            $(#[$field])*
            old: Arc<Old>,
            #[transient(build = default)]
            $(#[$field])*
            fresh: Old,
            #[transient(build = default)]
            #[$level(deprecated)]
            leveled: Old,
        }
    };
}

pub mod on_fields {
    #[allow(deprecated)]
    use super::{Arc, Old};

    shop!(; #[allow(deprecated)]; allow);
}

pub mod under_nested_conditions {
    #[allow(deprecated)]
    use super::{Arc, Old};

    shop!(#[cfg_attr(all(), cfg_attr(all(), allow(deprecated)))]; #[allow(deprecated)]; expect);
}

#[container]
pub struct Expecting {
    #[singleton(build = default)]
    #[expect(deprecated)]
    old: Arc<Old>,
    #[transient(build = default)]
    #[expect(deprecated, reason = "kept")]
    fresh: Old,
    #[transient(build = default)]
    #[r#allow(deprecated)]
    raw: Old,
    #[transient(build = builder)]
    #[allow(deprecated, unused)]
    built: Old,
    #[singleton(deps = [old])]
    user: Arc<User>,
}

#[container]
#[allow(deprecated)]
#[forbid(private_interfaces, warnings)]
#[static_dispatch_for(Named as Names)]
pub struct Forbidding {
    #[transient(implementation = Mine, build = default)]
    #[forbid(private_interfaces)]
    names: Names,
}

#[container]
pub struct Contexts {
    #[transient(build = factory, context = Old)]
    #[allow(deprecated)]
    owned: Old,
    #[transient(build = factory, context = Old)]
    #[allow(deprecated)]
    other: Old,
    #[transient(deps = [owned, other], build = constructor(pair), context = Old)]
    #[allow(deprecated)]
    pair: User,
    #[transient(build = factory, context = &Old)]
    #[allow(deprecated)]
    borrowed: Old,
}

#[allow(deprecated)]
impl ContextsFactories for Contexts {
    fn build_owned(inputs: ContextsOwnedInputs) -> Old {
        inputs.context
    }

    fn build_other(inputs: ContextsOtherInputs) -> Old {
        inputs.context
    }

    fn build_borrowed(inputs: ContextsBorrowedInputs<'_>) -> Old {
        inputs.context.clone()
    }
}

#[container(concurrent_build = true)]
pub struct JoinedContexts {
    #[transient(build = factory, context = Old, async = true)]
    #[allow(deprecated)]
    owned: Old,
    #[transient(build = factory, context = Old, async = true)]
    #[allow(deprecated)]
    other: Old,
    #[transient(deps = [owned, other], build = constructor(pair), context = Old)]
    #[allow(deprecated)]
    pair: User,
}

#[allow(deprecated)]
impl JoinedContextsFactories for JoinedContexts {
    async fn build_owned(inputs: JoinedContextsOwnedInputs) -> Old {
        inputs.context
    }

    async fn build_other(inputs: JoinedContextsOtherInputs) -> Old {
        inputs.context
    }
}
