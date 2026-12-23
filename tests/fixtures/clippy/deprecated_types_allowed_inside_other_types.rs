//! Deprecated items allowed on a container, and on each field of another,
//! where they are inside other types: a trait of an `impl Trait`, a type in
//! the signature of a boxed closure, and a constant that a const argument
//! names, alone or in an expression. Nothing warns.

use snapfit::container;

#[deprecated]
#[derive(Default)]
pub struct Old;

#[deprecated]
pub trait OldTrait {}

#[allow(deprecated)]
impl OldTrait for Old {}

#[deprecated]
pub const SIZE: usize = 3;

pub struct Wrapped<const N: usize, T>(T);

#[allow(deprecated)]
impl<const N: usize> Wrapped<N, Old> {
    pub fn new(old: Old) -> Self {
        Self(old)
    }
}

#[container]
#[allow(deprecated)]
pub struct Shop {
    #[transient(build = factory)]
    opaque: impl OldTrait + Send + 'static,
    #[transient(build = factory, context = Box<dyn for<'x> Fn(&'x Old) -> Old + Send>, async = true)]
    boxed: impl OldTrait,
    #[transient(build = default)]
    old: Old,
    #[transient(deps = [old])]
    sized: Wrapped<{ SIZE }, Old>,
    #[transient(deps = [old])]
    computed: Wrapped<{ if true { SIZE } else { 1 } }, Old>,
}

#[allow(deprecated)]
impl ShopFactories for Shop {
    fn build_opaque(_inputs: ShopOpaqueInputs) -> impl OldTrait + Send + 'static {
        Old
    }

    async fn build_boxed(_inputs: ShopBoxedInputs) -> impl OldTrait {
        Old
    }
}

#[container]
pub struct Store {
    #[transient(build = factory)]
    #[allow(deprecated)]
    opaque: impl OldTrait + Send + 'static,
    #[transient(build = factory, context = Box<dyn for<'x> Fn(&'x Old) -> Old + Send>, async = true)]
    #[allow(deprecated)]
    boxed: impl OldTrait,
    #[transient(build = default)]
    #[allow(deprecated)]
    old: Old,
    #[transient(deps = [old])]
    #[allow(deprecated)]
    sized: Wrapped<{ SIZE }, Old>,
    #[transient(deps = [old])]
    #[allow(deprecated)]
    computed: Wrapped<{ if true { SIZE } else { 1 } }, Old>,
}

#[allow(deprecated)]
impl StoreFactories for Store {
    fn build_opaque(_inputs: StoreOpaqueInputs) -> impl OldTrait + Send + 'static {
        Old
    }

    async fn build_boxed(_inputs: StoreBoxedInputs) -> impl OldTrait {
        Old
    }
}
