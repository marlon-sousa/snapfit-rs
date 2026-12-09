//! Adapter: reads `context = <type>` on a field.

use itertools::Itertools;
use quote::quote;

use super::super::context_type::context_of;
use super::super::darling_models::{ContextMeta, TypeEntry};
use super::super::type_inspector::{compact_with_macros, type_macro_in};
use super::rules::attribute_error;
use crate::domain::{ArgumentProblem, Context, DependencyName, DomainError, DomainErrors};

#[cfg(test)]
mod tests;

/// The type the field's getter takes, as written, and the context a policy
/// checks, or none when the field writes no `context`. Every setting
/// written in another shape is refused, and so is a second one.
pub(super) fn read_context(
    name: &DependencyName,
    contexts: Vec<ContextMeta>,
) -> Result<Option<(syn::Type, Context<syn::Type>)>, DomainErrors> {
    let repeated =
        (contexts.len() > 1).then(|| attribute_error(name, ArgumentProblem::RepeatedContext));
    let (written, problems): (Vec<_>, Vec<_>) =
        contexts.into_iter().map(context_type).partition_result();
    let errors = problems
        .into_iter()
        .map(|problem| attribute_error(name, problem))
        .chain(repeated)
        .collect();
    DomainErrors::check(errors)?;
    written
        .into_iter()
        .next()
        .map(declared)
        .transpose()
        .map_err(DomainErrors::from)
}

fn declared(ty: syn::Type) -> Result<(syn::Type, Context<syn::Type>), DomainError> {
    let context = context_of(&ty)?;
    Ok((ty, context))
}

fn context_type(ContextMeta(entry): ContextMeta) -> Result<syn::Type, ArgumentProblem> {
    match entry {
        TypeEntry::Type(ty) => without_type_macro(ty),
        TypeEntry::Bare => Err(ArgumentProblem::BareContext),
        TypeEntry::InParentheses(written) => Err(ArgumentProblem::ContextInParentheses(written)),
        TypeEntry::Quoted(text) => Err(ArgumentProblem::QuotedContext(text)),
        TypeEntry::NotAType(written) => Err(ArgumentProblem::NotAContextType(written)),
    }
}

/// The context, unless a type macro anywhere in it hides what it writes.
fn without_type_macro(ty: syn::Type) -> Result<syn::Type, ArgumentProblem> {
    match type_macro_in(&ty) {
        None => Ok(ty),
        Some(type_macro) => Err(ArgumentProblem::TypeMacroInContext {
            context: compact_with_macros(quote!(#ty)),
            type_macro,
        }),
    }
}
