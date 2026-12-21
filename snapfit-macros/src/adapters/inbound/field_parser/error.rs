//! Adapter: reads `error = <type>` on a field.

use super::super::darling_models::{EnclosedEntry, ErrorMeta, TypeEntry};
use super::first_written::first_written;
use super::rules::attribute_error;
use super::unenclosed::read_unenclosed;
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

/// The error type one setting writes, also in brackets right after its
/// word, beside their refusal, or its problem, about the field.
fn written_error(
    name: &DependencyName,
    ErrorMeta(entry): ErrorMeta,
) -> Result<Accepted<syn::Type>, DomainErrors> {
    let read = |entry| Ok(error_type(entry).map_err(|problem| attribute_error(name, problem))?);
    read_unenclosed(name, entry, ArgumentProblem::ErrorEnclosed, read)
}

fn error_type(entry: TypeEntry) -> Result<syn::Type, ArgumentProblem> {
    match entry {
        TypeEntry::Type(ty) => Ok(ty),
        TypeEntry::Bare | TypeEntry::BlankQuote => Err(ArgumentProblem::BareError),
        TypeEntry::Enclosed(EnclosedEntry { written, .. }) => {
            Err(ArgumentProblem::ErrorEnclosed(Box::new(written)))
        }
        TypeEntry::Quoted(text) => Err(ArgumentProblem::QuotedError(text)),
        TypeEntry::NotAType(written) => Err(ArgumentProblem::NotAnErrorType(written)),
    }
}
