//! Error: the brackets a list is written in, which a setting's error names
//! when the setting takes no list, or takes it in other brackets. Plays the
//! role of its parent.

use derive_more::Display;

/// The brackets a list is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
pub(crate) enum Enclosure {
    #[display("parentheses")]
    Parentheses,
    #[display("{_0}")]
    Brackets(Brackets),
}

/// The brackets of a list other than parentheses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
pub(crate) enum Brackets {
    #[display("square brackets")]
    Square,
    #[display("braces")]
    Curly,
}

/// A value written in brackets right after a setting's word, such as the
/// `(Postgres)` of `implementation(Postgres)`, shown as written.
#[derive(Debug, Clone, PartialEq, Eq, Display)]
#[display("{}{value}{}", enclosure.open(), enclosure.close())]
pub(crate) struct Enclosed {
    pub(crate) enclosure: Enclosure,
    /// What the brackets hold, as written.
    pub(crate) value: String,
}

impl Enclosure {
    fn open(self) -> char {
        match self {
            Self::Parentheses => '(',
            Self::Brackets(Brackets::Square) => '[',
            Self::Brackets(Brackets::Curly) => '{',
        }
    }

    fn close(self) -> char {
        match self {
            Self::Parentheses => ')',
            Self::Brackets(Brackets::Square) => ']',
            Self::Brackets(Brackets::Curly) => '}',
        }
    }
}

/// A type written in brackets right after a setting's word, such as the
/// `{Disk}` of `implementation{Disk}`, with the type to write after `=`
/// instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EnclosedType {
    pub(crate) written: Enclosed,
    pub(crate) suggested: SuggestedType,
}

/// The type to write after `=` instead of the brackets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SuggestedType {
    /// One type, such as `Config`.
    One(String),
    /// The array the brackets' contents make, such as `[u8; 4]`.
    Array(String),
    /// Several types, as listed between commas, such as `Config, Clock`.
    Several(String),
    /// Brackets that hold no type the setting takes.
    NoType,
}
