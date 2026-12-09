//! Adapter: reads the settings of a field attribute, and those of one that does not read.

use super::super::build_setting::{WrittenBuild, field_construction};
use super::super::darling_models::{DependencyAttrMeta, Placed, UnreadableAttribute};
use super::asynchrony::read_async;
use super::context::read_context;
use super::deps::{Deps, read_deps};
use super::error::read_error;
use super::fallible::read_fallible;
use super::implementation::{WrittenImplementation, read_implementation};
use super::rules::attribute_error;
use derive_new::new;

use crate::domain::{
    ArgumentProblem, Context, DependencyName, DomainError, DomainErrors, Pipeline, SettingPlace,
};

#[cfg(test)]
mod tests;

/// What the settings of a field attribute say.
#[derive(Default)]
pub(super) struct Settings {
    pub(super) build: WrittenBuild,
    pub(super) deps: Deps,
    /// The `fallible` word, kept exactly when the field is fallible: the
    /// wrapping is spanned at it.
    pub(super) fallible: Option<syn::Ident>,
    /// The `async` word, kept exactly when what builds the field is
    /// awaited: the `.await` is spanned at it.
    pub(super) asynchrony: Option<syn::Ident>,
    pub(super) implementation: Option<WrittenImplementation>,
    /// The context as written, with what a policy checks of it.
    pub(super) context: Option<(syn::Type, Context<syn::Type>)>,
    pub(super) error: Option<syn::Type>,
}

/// A field attribute's settings, with the name of the field they are on.
#[derive(new)]
struct FieldAttribute<'a> {
    name: &'a DependencyName,
    meta: &'a DependencyAttrMeta,
}

/// The field's settings, or every problem they have.
/// Each setting must be checked apart from the others: one rescued from an
/// attribute that does not read is checked alone.
pub(super) fn read_settings(
    name: &DependencyName,
    meta: &DependencyAttrMeta,
) -> Result<Settings, DomainErrors> {
    Pipeline::new()
        .step(read_build)
        .step(read_field_deps)
        .step(read_field_fallible)
        .step(read_field_async)
        .step(read_field_implementation)
        .step(read_field_context)
        .step(read_field_error)
        .process(&FieldAttribute::new(name, meta), Settings::default())
}

fn read_build(attribute: &FieldAttribute<'_>, settings: &mut Settings) -> Result<(), DomainErrors> {
    settings.build = field_construction(attribute.name, attribute.meta.build.clone())?;
    Ok(())
}

fn read_field_deps(
    attribute: &FieldAttribute<'_>,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    settings.deps = read_deps(attribute.name, attribute.meta.deps.clone())?;
    Ok(())
}

fn read_field_fallible(
    attribute: &FieldAttribute<'_>,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    settings.fallible = read_fallible(attribute.name, attribute.meta.fallible.clone())?;
    Ok(())
}

fn read_field_async(
    attribute: &FieldAttribute<'_>,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    settings.asynchrony = read_async(attribute.name, attribute.meta.is_async.clone())?;
    Ok(())
}

fn read_field_implementation(
    attribute: &FieldAttribute<'_>,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    let implementations = attribute.meta.implementations.clone();
    settings.implementation = read_implementation(attribute.name, implementations)?;
    Ok(())
}

fn read_field_context(
    attribute: &FieldAttribute<'_>,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    settings.context = read_context(attribute.name, attribute.meta.contexts.clone())?;
    Ok(())
}

fn read_field_error(
    attribute: &FieldAttribute<'_>,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    settings.error = read_error(attribute.name, attribute.meta.errors.clone())?;
    Ok(())
}

/// The attribute's problem, then each setting written again, then the
/// problems of each setting that reads on its own, each at the setting it is
/// about when it is about one.
pub(super) fn unreadable_field_attribute(
    name: &DependencyName,
    unreadable: UnreadableAttribute<DependencyAttrMeta>,
) -> DomainErrors {
    let UnreadableAttribute {
        problem,
        repeated,
        settings,
    } = unreadable;
    let repeated = repeated.into_iter().map(|refusal| refused(name, refusal));
    let rest = settings.iter().flat_map(|setting| problems(name, setting));
    DomainErrors::new(refused(name, problem), repeated.chain(rest).collect())
}

fn refused(name: &DependencyName, refusal: Placed<ArgumentProblem>) -> DomainError {
    refusal
        .place
        .locate(attribute_error(name, refusal.value), SettingPlace::Field)
}

/// The problems of settings that read, at their place.
fn problems(name: &DependencyName, settings: &Placed<DependencyAttrMeta>) -> Vec<DomainError> {
    let found = read_settings(name, &settings.value)
        .err()
        .into_iter()
        .flatten();
    found
        .map(|error| settings.place.locate(error, SettingPlace::Field))
        .collect()
}
