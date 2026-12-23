//! Entity: which borrows the value of a transient whose type holds an
//! `impl Trait` may keep. Plays the role of its parent.

/// Which lifetimes each `impl Trait` of a transient's type captures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Capturing {
    /// Those the edition of the user's crate says.
    #[default]
    ByEdition,
    /// The borrow of the container or the provider and that of the context,
    /// as edition 2024 captures them, whatever the edition.
    EveryBorrow,
}
