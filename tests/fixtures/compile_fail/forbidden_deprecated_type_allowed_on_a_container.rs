//! A crate that forbids `deprecated` and expects it on a container, allows it
//! on another, allows it on a third under a condition that holds, and on a
//! fourth under one that does not, which rustc accepts.

#![forbid(deprecated)]

#[derive(Clone, Default)]
pub struct Cart;

#[snapfit::container]
#[expect(deprecated)]
pub struct Expecting {
    #[singleton(build = default)]
    cart: Cart,
}

#[snapfit::container]
#[allow(deprecated)]
pub struct Allowing {
    #[singleton(build = default)]
    cart: Cart,
}

#[snapfit::container]
#[cfg_attr(all(), allow(deprecated))]
pub struct Conditional {
    #[singleton(build = default)]
    cart: Cart,
}

#[snapfit::container]
#[cfg_attr(any(), allow(deprecated))]
pub struct Unmet {
    #[singleton(build = default)]
    cart: Cart,
}
