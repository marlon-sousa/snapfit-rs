//! A crate that forbids `deprecated` and allows it on a transient, whose
//! allow snapfit keeps on what it writes for it, where the forbid refuses it.

#![forbid(deprecated)]

#[derive(Default)]
pub struct Cart;

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Store {
    #[transient]
    #[allow(deprecated)]
    cart: Cart,
}
