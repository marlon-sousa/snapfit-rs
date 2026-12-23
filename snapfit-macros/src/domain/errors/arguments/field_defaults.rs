//! Error: what is wrong with a `field_defaults` that is not written with
//! settings in parentheses. Plays the role of its parent.

use derive_more::Display;

use super::Brackets;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
pub(crate) enum FieldDefaultsProblem {
    #[display(
        "the setting 'field_defaults' needs a value, such as field_defaults(leaf_build = default)"
    )]
    Bare,
    #[display(
        "field_defaults takes its settings in parentheses, not after '=', such as field_defaults(async = true)"
    )]
    Assigned,
    #[display(
        "field_defaults takes its settings in parentheses, not in {_0}, such as field_defaults(async = true)"
    )]
    InBrackets(Brackets),
    #[display(
        "field_defaults() is empty, so it sets no default; a container can leave field_defaults out, or name a default in it, such as field_defaults(async = true)"
    )]
    Empty,
}
