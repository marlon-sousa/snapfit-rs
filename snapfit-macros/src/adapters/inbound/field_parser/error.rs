//! Adapter: reads `error = <type>` on a field.

use super::super::darling_models::{ErrorMeta, TypeEntry};
use super::first_written::first_written;
use super::rules::attribute_error;
use crate::domain::{Accepted, ArgumentProblem, DependencyName, DomainErrors};

#[cfg(test)]
mod tests;

/// The error type the field names, as written, or none when it writes no
/// `error`. Every setting written in another shape is refused, and so is a
/// second one.
pub(super) fn read_error(
    name: &DependencyName,
    errors: Vec<ErrorMeta>,
) -> Result<Accepted<Option<syn::Type>>, DomainErrors> {
    let read = |meta| written_error(name, meta);
    let repeated = attribute_error(name, ArgumentProblem::RepeatedError);
    first_written(errors, read, repeated)
}

/// The error type one setting writes, or its problem, about the field.
fn written_error(name: &DependencyName, meta: ErrorMeta) -> Result<syn::Type, DomainErrors> {
    Ok(error_type(meta).map_err(|problem| attribute_error(name, problem))?)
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
