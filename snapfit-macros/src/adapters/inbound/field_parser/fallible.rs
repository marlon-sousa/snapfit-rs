//! Adapter: reads `fallible = ...` on a field.

use super::super::darling_models::BooleanMeta;
use super::rules::attribute_error;
use super::worded::WordedSetting;
use crate::domain::{ArgumentProblem, DependencyName, DomainError, Fallibility};

#[cfg(test)]
mod tests;

/// What the field writes of `fallible`, with the `fallible` word of
/// `fallible = true`, where the field's error is wrapped, so that a builder
/// that returns a plain value is reported there.
pub(super) fn read_fallible(
    name: &DependencyName,
    fallible: Option<BooleanMeta>,
) -> Result<WordedSetting<Fallibility>, DomainError> {
    let problem = match fallible {
        Some(BooleanMeta::True(word)) => return Ok(WordedSetting::on(Fallibility::Fallible, word)),
        Some(BooleanMeta::False) => return Ok(WordedSetting::off(Fallibility::Infallible)),
        None => return Ok(WordedSetting::default()),
        Some(BooleanMeta::Bare) => ArgumentProblem::BareFallible,
        Some(BooleanMeta::InParentheses) => ArgumentProblem::FallibleInParentheses,
        Some(BooleanMeta::NotABoolean(written)) => ArgumentProblem::NotAFallibleValue(written),
    };
    Err(attribute_error(name, problem))
}
