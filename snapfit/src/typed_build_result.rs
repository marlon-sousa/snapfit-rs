//! Entity: hands what built a fallible field that names its error back as
//! the `Result` it is, for the code `#[container]` generates.

#[cfg(test)]
mod tests;

/// What builds a field marked `fallible = true` that names its error type:
/// a `Result`, whose error the generated code then checks is that type.
/// Its message is what a user reads when the builder returns a plain value.
#[diagnostic::on_unimplemented(
    message = "the field is marked `fallible = true`, so what builds it must return a `Result`, not `{Self}`",
    label = "this field is marked `fallible = true`",
    note = "the `Result`'s error must be the type the field's `error` names"
)]
pub trait TypedBuildResult {
    /// The field's value, when building it succeeded.
    type Value;
    /// The field's own error, when building it failed.
    type Error;

    fn into_result(self) -> Result<Self::Value, Self::Error>;
}

impl<T, E> TypedBuildResult for Result<T, E> {
    type Value = T;
    type Error = E;

    fn into_result(self) -> Self {
        self
    }
}
