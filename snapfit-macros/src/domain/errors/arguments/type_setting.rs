//! Error: the words for a setting that takes one type after `=`, written
//! with brackets right after its word instead. Plays the role of its parent.

use derive_more::Display;

use super::{EnclosedType, SuggestedType};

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
    /// `implementations`, and several types or an array given to `error`
    /// are asked for one type.
    pub(super) fn enclosed(self, enclosed: &EnclosedType) -> String {
        let EnclosedType { written, suggested } = enclosed;
        let enclosure = written.enclosure;
        let refused = format!("'{self}{written}' writes its type in {enclosure}");
        match (self, suggested) {
            (Self::Implementation, SuggestedType::Several(types)) => format!(
                "'{self}{written}' names several types in {enclosure}, and {self} takes one; to list the types a factory may return, write implementations = [{types}]"
            ),
            (Self::Error, SuggestedType::Several(_) | SuggestedType::Array(_)) => format!(
                "'{self}{written}' names several types in {enclosure}, and {self} takes one; write the type of the error that building the field returns, such as {self} = {}",
                self.example()
            ),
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
