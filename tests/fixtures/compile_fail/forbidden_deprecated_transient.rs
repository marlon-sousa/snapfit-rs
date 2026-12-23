//! A crate that forbids `deprecated` and deprecates a transient, whose
//! getters are deprecated and which snapfit names under an allow of
//! `deprecated`, which the forbid refuses.

#![forbid(deprecated)]

#[derive(Default)]
pub struct Cart;

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Store {
    #[transient]
    #[deprecated = "use the basket"]
    cart: Cart,
}
