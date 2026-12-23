//! A singleton and a transient each marked with a `#[deprecated]` that
//! rustc cannot read, which it refuses once for each, with no error from
//! snapfit.

#[derive(Clone, Default)]
pub struct Config;

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Shop {
    #[singleton]
    #[deprecated = 5]
    config: Config,
    #[transient]
    #[deprecated = 5]
    spare: Config,
}
