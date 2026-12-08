//! Adapter: reads the settings of a field attribute, and those of one that does not read.

use super::super::build_setting::{WrittenBuild, field_construction};
use super::super::darling_models::{DependencyAttrMeta, UnreadableAttribute};
use super::context::read_context;
use super::deps::{Deps, read_deps};
use super::error::read_error;
use super::fallible::read_fallible;
use super::implementation::{WrittenImplementation, read_implementation};
use super::rules::attribute_error;
use crate::domain::{Context, DependencyName, DomainErrors};

#[cfg(test)]
mod tests;

/// What the settings of a field attribute say.
pub(super) struct Settings {
    pub(super) build: WrittenBuild,
    pub(super) deps: Deps,
    /// The `fallible` word, kept exactly when the field is fallible: the
    /// wrapping is spanned at it.
    pub(super) fallible: Option<syn::Ident>,
    pub(super) implementation: Option<WrittenImplementation>,
    /// The context as written, with what a policy checks of it.
    pub(super) context: Option<(syn::Type, Context<syn::Type>)>,
    pub(super) error: Option<syn::Type>,
}

/// The field's settings, or every problem they have.
/// Each setting must be checked apart from the others: one rescued from an
/// attribute that does not read is checked alone.
pub(super) fn read_settings(
    name: &DependencyName,
    meta: DependencyAttrMeta,
) -> Result<Settings, DomainErrors> {
    let (build, deps, fallible, implementation, context, error) = DomainErrors::all((
        field_construction(name, meta.build).map_err(DomainErrors::from),
        read_deps(name, meta.deps),
        read_fallible(name, meta.fallible).map_err(DomainErrors::from),
        read_implementation(name, meta.implementations),
        read_context(name, meta.contexts),
        read_error(name, meta.errors),
    ))?;
    Ok(Settings {
        build,
        deps,
        fallible,
        implementation,
        context,
        error,
    })
}

/// The attribute's problem, then the problems of each setting that reads on its own.
pub(super) fn unreadable_field_attribute(
    name: &DependencyName,
    unreadable: UnreadableAttribute<DependencyAttrMeta>,
) -> DomainErrors {
    let UnreadableAttribute { problem, settings } = unreadable;
    let found = settings
        .into_iter()
        .map(|setting| read_settings(name, setting));
    let rest = found.filter_map(Result::err).flatten();
    DomainErrors::new(attribute_error(name, problem), rest.collect())
}
