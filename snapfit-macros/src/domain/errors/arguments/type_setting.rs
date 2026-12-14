//! Error: the words for a setting that takes one type after `=`, written
//! with brackets right after its word instead. Plays the role of its parent.

use derive_more::Display;

use super::{Enclosed, EnclosedList, EnclosedType, ListEntries, SuggestedType};

/// A setting that takes one type after `=`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
#[display(rename_all = "lowercase")]
pub(super) enum TypeSetting {
    Implementation,
    Context,
    Error,
}

impl TypeSetting {
    /// A type this setting takes, for its words to show.
    fn example(self) -> &'static str {
        match self {
            Self::Implementation => "StripeGateway",
            Self::Context => "&ReportRequest",
            Self::Error => "OpenFailed",
        }
    }

    /// The words for this setting followed by brackets instead of `=`,
    /// where several types given to `implementation` are pointed to
    /// `implementations`, an array given to `implementation`, which builds
    /// none, is asked for a type, and several types or an array given to
    /// `error` are asked for one type.
    pub(super) fn enclosed(self, enclosed: &EnclosedType) -> String {
        let EnclosedType { written, suggested } = enclosed;
        let enclosure = written.enclosure;
        let refused = format!("'{self}{written}' writes its type in {enclosure}");
        match (self, suggested) {
            (Self::Implementation, SuggestedType::Several(types)) => format!(
                "'{self}{written}' names several types in {enclosure}, and {self} takes one; to list the types a factory may return, write implementations = [{types}]"
            ),
            (Self::Error, SuggestedType::Array(_)) => format!(
                "'{self}{written}' writes an array in {enclosure}, and {self} takes one error type; write the type of the error that building the field returns, such as {self} = {}",
                self.example()
            ),
            (Self::Error, SuggestedType::Several(_)) => format!(
                "'{self}{written}' names several types in {enclosure}, and {self} takes one; write the type of the error that building the field returns, such as {self} = {}",
                self.example()
            ),
            (Self::Implementation, SuggestedType::Array(_)) => array_in_implementation(written),
            (_, SuggestedType::One(one) | SuggestedType::Array(one)) => {
                format!("{refused}; write it after an equals sign: {self} = {one}")
            }
            (_, SuggestedType::Several(types)) => {
                format!("{refused}; write it after an equals sign: {self} = ({types})")
            }
            (_, SuggestedType::NoType) => format!(
                "{refused}; write its type after an equals sign, such as {self} = {}",
                self.example()
            ),
        }
    }
}

/// The words for `implementation` followed by brackets holding a list,
/// pointing to `implementations`; for an empty list, a list holding no
/// type it builds, or an array, asking for the one type; and for nested
/// square brackets, asking for one list.
pub(super) fn list_in_implementation(list: &EnclosedList) -> String {
    let EnclosedList { written, entries } = list;
    let enclosure = written.enclosure;
    let refused = format!("'implementation{written}' writes");
    let instead =
        "and implementation takes one type; to list the types a factory may return, write";
    match entries {
        ListEntries::Written(entries) if entries.is_empty() => format!(
            "{refused} an empty list in {enclosure}; write the one type the container builds after an equals sign, such as implementation = {}",
            TypeSetting::Implementation.example()
        ),
        ListEntries::Written(entries) => {
            format!("{refused} a list in {enclosure}, {instead} implementations = [{entries}]")
        }
        ListEntries::Array => array_in_implementation(written),
        ListEntries::Untaken => format!(
            "{refused} a list in {enclosure} holding an entry that is no type the container can build, and implementation takes one type; write the one type the container builds after an equals sign, such as implementation = {}",
            TypeSetting::Implementation.example()
        ),
        ListEntries::Nested => format!(
            "{refused} square brackets inside its {enclosure}, {instead} them in one list, such as implementations = [Postgres, Sqlite]"
        ),
    }
}

/// The words for `implementation` followed by brackets making an array,
/// which it cannot build, asking for its type.
fn array_in_implementation(written: &Enclosed) -> String {
    let implementation = TypeSetting::Implementation;
    format!(
        "'{implementation}{written}' writes an array in {}, and {implementation} takes one type the container builds; write it after an equals sign, such as {implementation} = {}",
        written.enclosure,
        implementation.example()
    )
}
