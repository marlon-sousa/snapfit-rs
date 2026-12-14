//! Adapter: a build written in brackets where `build` and `leaf_build` take
//! `=` or parentheses: the build to offer after `=` instead, when it is one
//! that setting takes, and the refusal of a build word followed by braces.
//! Plays the role of its parent.

use itertools::Either;

use super::super::darling_models::BuildMeta;
use super::written::written;
use crate::domain::{ArgumentProblem, BracedWord, BuildSetting, ShapeProblem};

/// The build `inside` holds, as written, when `setting` takes it.
pub(super) fn suggested(setting: BuildSetting, inside: Option<&BuildMeta>) -> Option<String> {
    inside
        .filter(|build| build.is_taken_by(setting))
        .map(written)
}

/// `setting = word{value}` refused: for a build word, offering the braces
/// as parentheses when `setting` takes the build they make, and for any
/// other word, as no way of building.
pub(super) fn in_braces(
    setting: BuildSetting,
    word: Either<BracedWord, String>,
    value: String,
    as_call: Option<&BuildMeta>,
) -> ArgumentProblem {
    let problem = match word {
        Either::Left(word) => ShapeProblem::BuildInBraces {
            setting,
            word,
            value,
            suggested: suggested(setting, as_call),
        },
        Either::Right(word) => ShapeProblem::NoBuildInBraces {
            setting,
            word,
            value,
        },
    };
    ArgumentProblem::Shape(Box::new(problem))
}

#[cfg(test)]
mod tests;
