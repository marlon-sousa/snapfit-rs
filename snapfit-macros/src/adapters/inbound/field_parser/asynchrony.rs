//! Adapter: reads `async = ...` on a field.

use super::super::darling_models::BooleanMeta;
use super::rules::attribute_error;
use crate::domain::{ArgumentProblem, DependencyName, DomainError, Execution};

#[cfg(test)]
mod tests;

/// Async for `async = true`, sync when the field says `async = false` or
/// leaves the setting out.
pub(super) fn read_async(
    name: &DependencyName,
    asynchrony: Option<BooleanMeta>,
) -> Result<Execution, DomainError> {
    let problem = match asynchrony {
        Some(BooleanMeta::True(_)) => return Ok(Execution::Async),
        None | Some(BooleanMeta::False) => return Ok(Execution::Sync),
        Some(BooleanMeta::Bare) => ArgumentProblem::BareAsync,
        Some(BooleanMeta::InParentheses) => ArgumentProblem::AsyncInParentheses,
        Some(BooleanMeta::NotABoolean(written)) => ArgumentProblem::NotAnAsyncValue(written),
    };
    Err(attribute_error(name, problem))
}
