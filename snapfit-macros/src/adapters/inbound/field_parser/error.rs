//! Adapter: reads `error = <type>` on a field.

use itertools::Itertools;

use super::super::darling_models::{ErrorMeta, TypeEntry};
use super::rules::attribute_error;
use crate::domain::{ArgumentProblem, DependencyName, DomainErrors};

#[cfg(test)]
mod tests;

/// The error type the field names, as written, or none when it writes no
/// `error`. Every setting written in another shape is refused, and so is a
/// second one.
pub(super) fn read_error(
    name: &DependencyName,
    errors: Vec<ErrorMeta>,
) -> Result<Option<syn::Type>, DomainErrors> {
    let repeated =
        (errors.len() > 1).then(|| attribute_error(name, ArgumentProblem::RepeatedError));
    let (written, problems): (Vec<_>, Vec<_>) =
        errors.into_iter().map(error_type).partition_result();
    let refusals = problems
        .into_iter()
        .map(|problem| attribute_error(name, problem))
        .chain(repeated)
        .collect();
    DomainErrors::check(refusals)?;
    Ok(written.into_iter().next())
}

fn error_type(ErrorMeta(entry): ErrorMeta) -> Result<syn::Type, ArgumentProblem> {
    match entry.empty_as_bare() {
        TypeEntry::Type(ty) => Ok(ty),
        TypeEntry::Bare => Err(ArgumentProblem::BareError),
        TypeEntry::Enclosed(written) => Err(ArgumentProblem::ErrorEnclosed(Box::new(written))),
        TypeEntry::Quoted(text) => Err(ArgumentProblem::QuotedError(text)),
        TypeEntry::NotAType(written) => Err(ArgumentProblem::NotAnErrorType(written)),
    }
}
