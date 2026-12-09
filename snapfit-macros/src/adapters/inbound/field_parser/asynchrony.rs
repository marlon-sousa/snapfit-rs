//! Adapter: reads `async = ...` on a field.

use super::super::darling_models::BooleanMeta;
use super::rules::attribute_error;
use crate::domain::{ArgumentProblem, DependencyName, DomainError};

#[cfg(test)]
mod tests;

/// The `async` word of `async = true`, or none when the field says `async =
/// false` or leaves the setting out.
pub(super) fn read_async(
    name: &DependencyName,
    asynchrony: Option<BooleanMeta>,
) -> Result<Option<syn::Ident>, DomainError> {
    let problem = match asynchrony {
        Some(BooleanMeta::True(word)) => return Ok(Some(word)),
        None | Some(BooleanMeta::False) => return Ok(None),
        Some(BooleanMeta::Bare) => ArgumentProblem::BareAsync,
        Some(BooleanMeta::InParentheses) => ArgumentProblem::AsyncInParentheses,
        Some(BooleanMeta::NotABoolean(written)) => ArgumentProblem::NotAnAsyncValue(written),
    };
    Err(attribute_error(name, problem))
}
