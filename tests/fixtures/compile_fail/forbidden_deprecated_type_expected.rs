//! A crate that forbids `deprecated` and expects it on a singleton and on a
//! transient. rustc refuses the singleton's `expect` on the struct's field,
//! and the `allow` snapfit writes from each, at the user's own word.

#![forbid(deprecated)]

#[derive(Clone, Default)]
pub struct Cart;

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Store {
    #[singleton]
    #[expect(deprecated)]
    kept: Cart,
    #[transient]
    #[expect(deprecated)]
    cart: Cart,
}
