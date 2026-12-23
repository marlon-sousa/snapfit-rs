//! Adapter: the words that change how a printer writes what follows them.
//! Plays the role of its parent.

use strum::EnumString;

use super::Last;

/// A keyword a type or a value follows, such as `dyn`, `as` or `let`, or
/// one that starts an item, such as `fn` or `struct`.
#[derive(Clone, Copy, PartialEq, Eq, EnumString)]
#[strum(serialize_all = "lowercase")]
pub(super) enum Keyword {
    Dyn,
    Impl,
    Mut,
    Const,
    Static,
    As,
    Unsafe,
    Extern,
    Where,
    In,
    If,
    Else,
    Match,
    While,
    Loop,
    Let,
    Return,
    Break,
    Move,
    Async,
    For,
    Fn,
    Struct,
    Enum,
    Trait,
    Type,
    Mod,
}

impl Keyword {
    /// What the keyword leaves written last: `for`, whose `<` starts a
    /// binder, a keyword, or, for an item's keyword such as the `fn` of
    /// `fn(u8)`, a word, which its brackets follow with no space.
    pub(super) fn written_last(self) -> Last {
        match self {
            Self::For => Last::For,
            Self::Fn | Self::Struct | Self::Enum | Self::Trait | Self::Type | Self::Mod => {
                Last::Word
            }
            _ => Last::Keyword,
        }
    }
}
