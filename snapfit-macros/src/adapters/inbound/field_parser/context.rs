//! Adapter: reads `context = <type>` on a field.

use super::super::context_type::context_of;
use super::super::darling_models::{ContextMeta, EnclosedEntry, TypeEntry};
use super::super::type_inspector::{quoted_type, type_macro_in};
use super::first_written::first_written;
use super::rules::attribute_error;
use super::unenclosed::read_unenclosed;
use crate::domain::{
    Accepted, ArgumentProblem, Context, DependencyName, DomainError, DomainErrors,
};

#[cfg(test)]
mod tests;

/// The type the field's getter takes, as written, and the context a policy
/// checks, or none when the field writes no `context`. Every setting
/// written in another shape is refused, and so is a second one.
pub(super) fn read_context(
    name: &DependencyName,
    contexts: Vec<ContextMeta>,
) -> Result<Accepted<Option<(syn::Type, Context)>>, DomainErrors> {
    let read = |meta| written_context(name, meta);
    let repeated = attribute_error(name, ArgumentProblem::RepeatedContext);
    first_written(contexts, read, repeated)
}

/// The context one setting writes, also in brackets right after its word,
/// beside their refusal, or its problems, about the field.
fn written_context(
    name: &DependencyName,
    ContextMeta(entry): ContextMeta,
) -> Result<Accepted<(syn::Type, Context)>, DomainErrors> {
    let read = |entry| declared_context(name, entry);
    read_unenclosed(name, entry, ArgumentProblem::ContextEnclosed, read)
}

fn declared_context(
    name: &DependencyName,
    entry: TypeEntry,
) -> Result<(syn::Type, Context), DomainErrors> {
    let ty = context_type(entry).map_err(|problem| attribute_error(name, problem))?;
    Ok(declared(ty)?)
}

fn declared(ty: syn::Type) -> Result<(syn::Type, Context), DomainError> {
    let context = context_of(&ty)?;
    Ok((ty, context))
}

fn context_type(entry: TypeEntry) -> Result<syn::Type, ArgumentProblem> {
    match entry {
        TypeEntry::Type(ty) => without_type_macro(ty),
        TypeEntry::Bare | TypeEntry::BlankQuote => Err(ArgumentProblem::BareContext),
        TypeEntry::Enclosed(EnclosedEntry { written, .. }) => {
            Err(ArgumentProblem::ContextEnclosed(Box::new(written)))
        }
        TypeEntry::Quoted(text) => Err(ArgumentProblem::QuotedContext(text)),
        TypeEntry::NotAType(written) => Err(ArgumentProblem::NotAContextType(written)),
    }
}

/// The context, unless a type macro anywhere in it hides what it writes.
fn without_type_macro(ty: syn::Type) -> Result<syn::Type, ArgumentProblem> {
    match type_macro_in(&ty) {
        None => Ok(ty),
        Some(type_macro) => Err(ArgumentProblem::TypeMacroInContext {
            context: quoted_type(&ty),
            type_macro,
        }),
    }
}
