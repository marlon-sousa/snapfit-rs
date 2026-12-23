//! A singleton and a transient deprecated since what is no version, which
//! clippy reports once for each, though their getters carry the attribute.

#![warn(clippy::deprecated_semver)]

#[derive(Clone, Default)]
pub struct Config;

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Store {
    #[singleton]
    #[deprecated(since = "1", note = "use the cart")]
    config: Config,
    #[transient]
    #[deprecated(since = "1", note = "use the basket")]
    cart: Config,
}
