//! Error: the brackets a list is written in, which a setting's error names
//! when the setting takes no list, or takes it in other brackets, and a
//! field's attribute written again with its settings in parentheses. Plays
//! the role of its parent.

use derive_more::Display;

use crate::domain::Lifecycle;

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

/// A list written in brackets right after a setting's word, such as the
/// `([config])` of `deps([config])`, with what to write between square
/// brackets after `=` instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EnclosedList {
    pub(crate) written: Enclosed,
    pub(crate) entries: ListEntries,
}

/// What brackets right after a setting's word hold, as a list's entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ListEntries {
    /// The entries to copy: those of the one list in square brackets the
    /// brackets hold, such as the `config` of `([config])`, or else what
    /// they hold, such as the `config` of `(config)`.
    Written(String),
    /// Square brackets starting an entry beside other entries, such as
    /// `([config], [disk])` or `([config] + 1)`, or a list starting an
    /// entry of the one list, such as `([[config]])`, which leave no one
    /// list to copy.
    Nested,
    /// An array's contents, such as `(config; 4)`, which are no list.
    Array,
    /// Brackets, or the one list they hold, holding an entry the setting
    /// cannot take, such as `(config + 1)` or `([dyn Reader])`, which
    /// leave no list to copy.
    Untaken,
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

/// A field's attribute with its settings in parentheses, or bare when it
/// has none.
pub(super) fn in_parentheses(lifecycle: Lifecycle, settings: &str) -> String {
    match settings {
        "" => format!("#[{lifecycle}]"),
        _ => format!("#[{lifecycle}({settings})]"),
    }
}
