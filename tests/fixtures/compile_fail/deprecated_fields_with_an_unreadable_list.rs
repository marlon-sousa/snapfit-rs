//! Singletons and transients marked with a `#[deprecated]` whose list rustc
//! cannot read, which it refuses once for each, with no error from snapfit.

#[derive(Clone, Default)]
pub struct Config;

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Shop {
    #[singleton]
    #[deprecated(until = "2.0.0")]
    unknown_key: Config,
    #[transient]
    #[deprecated(until = "2.0.0")]
    spare_unknown_key: Config,
    #[singleton]
    #[deprecated(since)]
    bare_since: Config,
    #[transient]
    #[deprecated(since)]
    spare_bare_since: Config,
    #[singleton]
    #[deprecated(note = 5)]
    numeric_note: Config,
    #[transient]
    #[deprecated(note = 5)]
    spare_numeric_note: Config,
    #[singleton]
    #[deprecated(note = "use the cart", note = "use the basket")]
    repeated_note: Config,
    #[transient]
    #[deprecated(note = "use the cart", note = "use the basket")]
    spare_repeated_note: Config,
    #[singleton]
    #[deprecated("use the cart")]
    bare_note: Config,
    #[transient]
    #[deprecated("use the cart")]
    spare_bare_note: Config,
    #[singleton]
    #[deprecated[]]
    square_brackets: Config,
    #[transient]
    #[deprecated[]]
    spare_square_brackets: Config,
    #[singleton]
    #[deprecated(suggestion = "cart")]
    suggestion: Config,
    #[transient]
    #[deprecated(suggestion = "cart")]
    spare_suggestion: Config,
}
