//! Error: the words for a setting that takes a list in square brackets
//! after `=`, written with brackets right after its word instead. Plays
//! the role of its parent.

use derive_more::Display;

use super::{Brackets, Enclosed, Enclosure};

/// A setting that takes a list in square brackets after `=`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
#[display(rename_all = "lowercase")]
pub(super) enum ListSetting {
    Deps,
    Implementations,
}

impl ListSetting {
    /// What the list holds, as its words call it.
    fn holds(self) -> &'static str {
        match self {
            Self::Deps => "fields",
            Self::Implementations => "types",
        }
    }

    /// The words for this setting followed by square brackets or braces
    /// holding `value`.
    pub(super) fn in_brackets(self, brackets: Brackets, value: &str) -> String {
        self.enclosed(&Enclosed {
            enclosure: Enclosure::Brackets(brackets),
            value: value.to_owned(),
        })
    }

    /// The words for this setting followed by brackets instead of `=`, or,
    /// for an empty list of implementations, the words asking for its types.
    pub(super) fn enclosed(self, written: &Enclosed) -> String {
        let Enclosed { enclosure, value } = written;
        if self == Self::Implementations && value.is_empty() {
            return format!(
                "'{self}{written}' lists no type; write the types the field's factory may return after an equals sign, such as implementations = [Postgres, Sqlite]"
            );
        }
        match enclosure {
            Enclosure::Brackets(Brackets::Square) => format!(
                "'{self}{written}' leaves out the equals sign before its square brackets; write {self} = [{value}]"
            ),
            Enclosure::Parentheses | Enclosure::Brackets(Brackets::Curly) => format!(
                "'{self}{written}' writes its {} in {enclosure}; write them in square brackets: {self} = [{value}]",
                self.holds()
            ),
        }
    }
}
