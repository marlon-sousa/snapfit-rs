//! Adapter: reads `fallible = ...` on a field.

use super::super::darling_models::BooleanMeta;
use super::rules::attribute_error;
use crate::domain::{ArgumentProblem, DependencyName, DomainError};

#[cfg(test)]
mod tests;

/// The `fallible` word of `fallible = true`, or none when the field says
/// `fallible = false` or leaves the setting out.
pub(super) fn read_fallible(
    name: &DependencyName,
    fallible: Option<BooleanMeta>,
) -> Result<Option<syn::Ident>, DomainError> {
    let problem = match fallible {
        Some(BooleanMeta::True(word)) => return Ok(Some(word)),
        None | Some(BooleanMeta::False) => return Ok(None),
        Some(BooleanMeta::Bare) => ArgumentProblem::BareFallible,
        Some(BooleanMeta::InParentheses) => ArgumentProblem::FallibleInParentheses,
        Some(BooleanMeta::NotABoolean(written)) => ArgumentProblem::NotAFallibleValue(written),
    };
    Err(attribute_error(name, problem))
}
