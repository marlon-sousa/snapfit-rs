//! Error: the words for a setting that takes a list in square brackets
//! after `=`, written with brackets right after its word instead. Plays
//! the role of its parent.

use derive_more::Display;

use super::{Brackets, EnclosedList, Enclosure, ListEntries};

/// An entry of `implementations = [...]` with no type in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
pub(crate) enum BlankEntry {
    /// Nothing between two commas, such as in `[Postgres,,]`.
    #[display(
        "implementations has an entry with no type between two commas; remove the extra comma, or write the type"
    )]
    BetweenCommas,
    /// A string with nothing but spaces in it, such as `""`.
    #[display(
        "implementations has a quoted entry with no type in it; write each type unquoted, such as implementations = [Postgres, Sqlite]"
    )]
    Quoted,
}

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

    /// One entry this setting takes, as its words call it.
    fn entry(self) -> &'static str {
        match self {
            Self::Deps => "field",
            Self::Implementations => "type the container can build",
        }
    }

    /// A list this setting takes, for its words to show.
    fn example(self) -> &'static str {
        match self {
            Self::Deps => "deps = [config]",
            Self::Implementations => "implementations = [Postgres, Sqlite]",
        }
    }

    /// The words for this setting followed by brackets instead of `=`;
    /// brackets with no one list to copy, or an empty list of
    /// implementations, are asked for the list.
    pub(super) fn enclosed(self, list: &EnclosedList) -> String {
        let EnclosedList { written, entries } = list;
        let enclosure = written.enclosure;
        let holds = self.holds();
        let example = self.example();
        match (self, entries, enclosure) {
            (_, ListEntries::Nested, _) => format!(
                "'{self}{written}' writes square brackets inside its {enclosure}; write the {holds} in one list in square brackets after an equals sign, such as {example}"
            ),
            (_, ListEntries::Untaken, _) => format!(
                "'{self}{written}' holds an entry that is no {}; write the {holds} in one list in square brackets after an equals sign, such as {example}",
                self.entry()
            ),
            (_, ListEntries::Array, _) => format!(
                "'{self}{written}' writes an array in {enclosure}; write the {holds} in one list in square brackets after an equals sign, such as {example}"
            ),
            (Self::Implementations, ListEntries::Written(entries), _) if entries.is_empty() => {
                format!(
                    "'{self}{written}' lists no type; write the types the field's factory may return after an equals sign, such as {example}"
                )
            }
            (_, ListEntries::Written(entries), Enclosure::Brackets(Brackets::Square)) => format!(
                "'{self}{written}' leaves out the equals sign before its square brackets; write {self} = [{entries}]"
            ),
            (_, ListEntries::Written(entries), _) => format!(
                "'{self}{written}' writes its {holds} in {enclosure}; write them in square brackets: {self} = [{entries}]"
            ),
        }
    }
}
