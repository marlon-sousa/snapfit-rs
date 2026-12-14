//! Adapter: reads `async = ...` on a field.

use super::super::darling_models::BooleanMeta;
use super::rules::attribute_error;
use super::worded::WordedSetting;
use crate::domain::{ArgumentProblem, BooleanProblem, DependencyName, DomainError, Execution};

#[cfg(test)]
mod tests;

/// What the field writes of `async`, with the `async` word of `async =
/// true`, where the `.await` is spanned.
pub(super) fn read_async(
    name: &DependencyName,
    asynchrony: Option<BooleanMeta>,
) -> Result<WordedSetting<Execution>, DomainError> {
    let problem = match asynchrony {
        Some(BooleanMeta::True(word)) => return Ok(WordedSetting::On(Execution::Async, word)),
        Some(BooleanMeta::False) => return Ok(WordedSetting::Off(Execution::Sync)),
        None => return Ok(WordedSetting::Unwritten),
        Some(BooleanMeta::Bare) => ArgumentProblem::Boolean(BooleanProblem::BareAsync),
        Some(BooleanMeta::Enclosed(enclosure)) => {
            ArgumentProblem::Boolean(BooleanProblem::AsyncEnclosed(enclosure))
        }
        Some(BooleanMeta::NotABoolean(written)) => {
            ArgumentProblem::Boolean(BooleanProblem::NotAnAsyncValue(written))
        }
    };
    Err(attribute_error(name, problem))
}
