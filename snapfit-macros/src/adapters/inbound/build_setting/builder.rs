//! Adapter: reads `build = builder` and `build = builder(start = ..., finish = ...)`.

use quote::format_ident;

use super::super::darling_models::BuilderSettings;
use super::written::written_settings;
use crate::adapters::syntax::{BuilderSyntax, located_at};
use crate::domain::{BuilderMethods, BuilderProblem, DependencyName, DomainError, FunctionName};

#[cfg(test)]
mod tests;

/// The functions the builder chain starts and finishes with: the ones the
/// settings name, and `builder` and `build`, borrowing the `builder` word,
/// for the ones they leave out. Every setting that is not `start` or `finish`
/// with a function's name, once each, is refused, all in one error.
pub(super) fn methods(
    dependency: &DependencyName,
    word: &syn::Ident,
    settings: &[syn::Expr],
) -> Result<(BuilderMethods, BuilderSyntax), DomainError> {
    let read = BuilderSettings::read(settings);
    if !read.refused.is_empty() {
        Err(BuilderProblem::InvalidSetting {
            dependency: dependency.clone(),
            written: written_settings(&read.refused),
        })?;
    }
    let syntax = BuilderSyntax {
        start: read
            .start
            .unwrap_or_else(|| format_ident!("builder", span = located_at(word.span()))),
        finish: read
            .finish
            .unwrap_or_else(|| format_ident!("build", span = located_at(word.span()))),
    };
    let methods = BuilderMethods::new(
        FunctionName::new(syntax.start.to_string())?,
        FunctionName::new(syntax.finish.to_string())?,
    );
    Ok((methods, syntax))
}
