//! Adapter: reads a field's lifecycle attribute, `#[singleton(...)]` or
//! `#[transient(...)]`, and refuses a field that writes several beside every
//! problem of each. Plays the role of its parent.

use itertools::Itertools;

use super::super::darling_models::DependencyAttrMeta;
use super::field_builder::{LifecycleAttribute, attribute_settings};
use super::settings::{read_field_attribute, unreadable_field_attribute};
use crate::adapters::syntax::{FieldAttribute, attribute_word};
use crate::domain::{
    Accepted, AttributeProblem, DependencyName, DomainError, DomainErrors, Lifecycle,
    LifecyclePosition, SeveralLifecycles,
};

/// A `#[singleton]` or `#[transient]` written on the field, with the
/// lifecycle it declares.
struct Written<'a> {
    lifecycle: Lifecycle,
    attr: &'a syn::Attribute,
}

/// The field's one lifecycle attribute, read with the settings it refuses
/// beside it, none when it writes none, or every problem found.
pub(super) fn lifecycle_attr(
    attrs: &[syn::Attribute],
    name: &DependencyName,
) -> Result<Option<Accepted<LifecycleAttribute>>, DomainErrors> {
    match attrs.iter().filter_map(lifecycle_attribute).at_most_one() {
        Ok(written) => written
            .map(|written| read_lifecycle_attribute(name, written))
            .transpose(),
        Err(several) => Err(several_lifecycles(name, several)),
    }
}

/// The refusal of a field that declares several lifecycles, then every
/// problem of each of its lifecycle attributes, read on its own.
fn several_lifecycles<'a>(
    name: &DependencyName,
    several: impl Iterator<Item = Written<'a>>,
) -> DomainErrors {
    let several: Vec<_> = several.collect();
    let multiple = multiple_lifecycles(name, &several);
    let problems = several
        .into_iter()
        .zip((0..).map(LifecyclePosition))
        .flat_map(|(written, position)| attribute_problems(name, written, position));
    DomainErrors::new(multiple.into(), problems.collect())
}

/// Every problem of one lifecycle attribute and of its settings, read on
/// its own, as if the field had no other, each at that attribute.
fn attribute_problems(
    name: &DependencyName,
    written: Written<'_>,
    position: LifecyclePosition,
) -> Vec<DomainError> {
    let read = read_lifecycle_attribute(name, written);
    let problems = Accepted::problems(read.and_then(|read| attribute_settings(name, read)));
    problems
        .into_iter()
        .map(|problem| problem.in_lifecycle_attribute(position))
        .collect()
}

/// The attribute read, with the settings it refuses beside it, or every
/// problem it has.
fn read_lifecycle_attribute(
    name: &DependencyName,
    Written { lifecycle, attr }: Written<'_>,
) -> Result<Accepted<LifecycleAttribute>, DomainErrors> {
    match DependencyAttrMeta::from_attribute(lifecycle, attr) {
        Ok(read) => Ok(lifecycle_attribute_read(
            lifecycle,
            read_field_attribute(name, read),
        )),
        Err(unreadable) => Err(unreadable_field_attribute(name, unreadable)),
    }
}

fn lifecycle_attribute_read(
    lifecycle: Lifecycle,
    Accepted { value, refused }: Accepted<DependencyAttrMeta>,
) -> Accepted<LifecycleAttribute> {
    Accepted::new(LifecycleAttribute::new(lifecycle, value), refused)
}

fn multiple_lifecycles(name: &DependencyName, several: &[Written<'_>]) -> AttributeProblem {
    let mut lifecycles = several.iter().map(|written| written.lifecycle);
    let written = match lifecycles.all_equal_value() {
        Ok(lifecycle) => SeveralLifecycles::Repeated(lifecycle),
        Err(_) => SeveralLifecycles::Both,
    };
    AttributeProblem::MultipleLifecycles {
        dependency: name.clone(),
        written,
    }
}

/// `#[singleton]` or `#[transient]`, with the lifecycle it declares.
fn lifecycle_attribute(attr: &syn::Attribute) -> Option<Written<'_>> {
    let lifecycle = match attribute_word(attr)? {
        FieldAttribute::Singleton => Lifecycle::Singleton,
        FieldAttribute::Transient => Lifecycle::Transient,
        FieldAttribute::Dispatch => return None,
    };
    Some(Written { lifecycle, attr })
}
