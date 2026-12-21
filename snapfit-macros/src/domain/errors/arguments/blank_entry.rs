//! Error: the words for an entry of `implementations = [...]` with no
//! type in it. Plays the role of its parent.

use derive_more::Display;

/// An entry of `implementations = [...]` with no type in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
pub(crate) enum BlankEntry {
    /// Nothing between two commas, such as in `[Postgres,,]`.
    #[display(
        "implementations has an entry with no type between two commas; remove the extra comma, or write the type"
    )]
    BetweenCommas,
    /// A string with nothing but whitespace in it, such as `""`.
    #[display(
        "implementations has a quoted entry with no type in it; write each type unquoted, such as implementations = [Postgres, Sqlite]"
    )]
    Quoted,
}
