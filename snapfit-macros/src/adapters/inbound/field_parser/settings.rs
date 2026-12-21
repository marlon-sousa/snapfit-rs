//! Adapter: reads the settings of a field attribute, and those of one that does not read.

use super::super::build_setting::{WrittenBuild, field_construction};
use super::super::darling_models::{
    DependencyAttrMeta, Placed, ReadAttribute, UnreadableAttribute,
};
use super::asynchrony::read_async;
use super::context::read_context;
use super::deps::{Deps, read_deps};
use super::error::read_error;
use super::fallible::read_fallible;
use super::implementation::{WrittenImplementation, read_implementation};
use super::rules::attribute_error;
use super::worded::WordedSetting;
use derive_new::new;

use crate::domain::{
    Accepted, ArgumentProblem, Context, DependencyName, DomainError, DomainErrors, Execution,
    Fallibility, Pipeline, SettingPlace,
};

#[cfg(test)]
mod tests;

/// What the settings of a field attribute say.
#[derive(Default)]
pub(super) struct Settings {
    pub(super) build: WrittenBuild,
    pub(super) deps: Deps,
    pub(super) fallible: WordedSetting<Fallibility>,
    pub(super) asynchrony: WordedSetting<Execution>,
    pub(super) implementation: Option<WrittenImplementation>,
    /// The context as written, with what a policy checks of it.
    pub(super) context: Option<(syn::Type, Context)>,
    pub(super) error: Option<syn::Type>,
    /// The problems found that leave the settings readable, such as a
    /// setting written again.
    pub(super) refused: Vec<DomainError>,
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
) -> Result<Accepted<Settings>, DomainErrors> {
    let mut settings = Settings::default();
    let read = Pipeline::new()
        .step(read_build)
        .step(read_field_deps)
        .step(read_field_fallible)
        .step(read_field_async)
        .step(read_field_implementation)
        .step(read_field_context)
        .step(read_field_error)
        .run(&FieldAttribute::new(name, meta), &mut settings);
    let refused = std::mem::take(&mut settings.refused);
    Accepted::of(read.map(|()| settings), refused)
}

fn read_build(attribute: &FieldAttribute<'_>, settings: &mut Settings) -> Result<(), DomainErrors> {
    settings.build = field_construction(attribute.name, attribute.meta.build.clone())?;
    Ok(())
}

fn read_field_deps(
    attribute: &FieldAttribute<'_>,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    let (deps, refused) = read_deps(attribute.name, attribute.meta.deps.clone())?.into_parts();
    settings.deps = deps;
    settings.refused.extend(refused);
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
    let (implementation, refused) =
        read_implementation(attribute.name, implementations)?.into_parts();
    settings.implementation = implementation;
    settings.refused.extend(refused);
    Ok(())
}

fn read_field_context(
    attribute: &FieldAttribute<'_>,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    let (context, refused) =
        read_context(attribute.name, attribute.meta.contexts.clone())?.into_parts();
    settings.context = context;
    settings.refused.extend(refused);
    Ok(())
}

fn read_field_error(
    attribute: &FieldAttribute<'_>,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    let (error, refused) = read_error(attribute.name, attribute.meta.errors.clone())?.into_parts();
    settings.error = error;
    settings.refused.extend(refused);
    Ok(())
}

/// The settings read, with the refusal of each setting written again, then
/// the problems of each copy that reads alone, each at the copy.
pub(super) fn read_field_attribute(
    name: &DependencyName,
    read: ReadAttribute<DependencyAttrMeta>,
) -> Accepted<DependencyAttrMeta> {
    let ReadAttribute {
        settings,
        repeated,
        copies,
    } = read;
    let repeated = repeated.into_iter().map(|refusal| refused(name, refusal));
    let copies = copies.iter().flat_map(|copy| problems(name, copy));
    Accepted::new(settings, repeated.chain(copies).collect())
}

/// Each of the attribute's problems, then each setting written again, then the
/// problems of each setting that reads on its own, each at the setting it is
/// about when it is about one.
pub(super) fn unreadable_field_attribute(
    name: &DependencyName,
    unreadable: UnreadableAttribute<DependencyAttrMeta>,
) -> DomainErrors {
    let UnreadableAttribute {
        problem,
        further,
        settings,
    } = unreadable;
    let further = further.into_iter().map(|refusal| refused(name, refusal));
    let rest = settings.iter().flat_map(|setting| problems(name, setting));
    DomainErrors::new(refused(name, problem), further.chain(rest).collect())
}

fn refused(name: &DependencyName, refusal: Placed<ArgumentProblem>) -> DomainError {
    refusal
        .place
        .locate(attribute_error(name, refusal.value), SettingPlace::Field)
}

/// The problems of settings that read, at their place.
fn problems(name: &DependencyName, settings: &Placed<DependencyAttrMeta>) -> Vec<DomainError> {
    Accepted::problems(read_settings(name, &settings.value))
        .into_iter()
        .map(|error| settings.place.locate(error, SettingPlace::Field))
        .collect()
}
