//! Adapter: reads one field and its snapfit attributes into a dependency declaration.

use itertools::Itertools;
use syn::ext::IdentExt;

use super::darling_models::DependencyAttrMeta;
use crate::adapters::syntax::{FieldAttribute, FieldDeclaration, attribute_word};
use crate::domain::{
    AttributeProblem, DeclarationProblem, DependencyName, DomainError, DomainErrors, Lifecycle,
    Pipeline, StaticDispatchProblem,
};

mod asynchrony;
mod context;
mod deps;
mod error;
mod fallible;
mod field_builder;
mod implementation;
mod rules;
mod settings;
#[cfg(test)]
mod tests;
mod worded;
mod written;

use field_builder::{FieldBuilder, LifecycleAttribute, NamedField};
use rules::ensure_unconditional;
use settings::unreadable_field_attribute;

/// The declaration, or every problem the field's attributes have.
pub(super) fn parse_field(field: &syn::Field) -> Result<FieldDeclaration, DomainErrors> {
    let named = named_field(field)?;
    Pipeline::new()
        .step(check_unconditional)
        .step(read_lifecycle)
        .step(check_old_dispatch)
        .process(&named, FieldBuilder::new(&named))?
        .build()
}

fn check_unconditional(
    named: &NamedField<'_>,
    _: &mut FieldBuilder<'_>,
) -> Result<(), DomainErrors> {
    Ok(ensure_unconditional(named.field, &named.name)?)
}

fn read_lifecycle(
    named: &NamedField<'_>,
    builder: &mut FieldBuilder<'_>,
) -> Result<(), DomainErrors> {
    builder.attribute = lifecycle_attr(&named.field.attrs, &named.name)?;
    Ok(())
}

fn check_old_dispatch(
    named: &NamedField<'_>,
    _: &mut FieldBuilder<'_>,
) -> Result<(), DomainErrors> {
    Ok(refuse_old_dispatch(named.field, &named.name)?)
}

/// The field with its name, or why it has none.
fn named_field(field: &syn::Field) -> Result<NamedField<'_>, DomainError> {
    let ident = field.ident.clone().ok_or(DeclarationProblem::TupleStruct)?;
    let name = DependencyName::new(ident.unraw().to_string())?;
    Ok(NamedField::new(field, name, ident))
}

fn lifecycle_attr(
    attrs: &[syn::Attribute],
    name: &DependencyName,
) -> Result<Option<LifecycleAttribute>, DomainErrors> {
    let matched = attrs
        .iter()
        .filter_map(lifecycle_attribute)
        .at_most_one()
        .map_err(|_| multiple_lifecycles(name))?;
    matched
        .map(|(lifecycle, attr)| {
            DependencyAttrMeta::from_attribute(lifecycle, attr)
                .map(|meta| LifecycleAttribute::new(lifecycle, meta))
                .map_err(|unreadable| unreadable_field_attribute(name, unreadable))
        })
        .transpose()
}

fn multiple_lifecycles(name: &DependencyName) -> AttributeProblem {
    AttributeProblem::MultipleLifecycles {
        dependency: name.clone(),
    }
}

/// `#[singleton]` or `#[transient]`, with the lifecycle it declares.
fn lifecycle_attribute(attr: &syn::Attribute) -> Option<(Lifecycle, &syn::Attribute)> {
    match attribute_word(attr)? {
        FieldAttribute::Singleton => Some((Lifecycle::Singleton, attr)),
        FieldAttribute::Transient => Some((Lifecycle::Transient, attr)),
        FieldAttribute::Dispatch => None,
    }
}

/// `#[dispatch(...)]`, refused whatever it holds.
fn refuse_old_dispatch(field: &syn::Field, name: &DependencyName) -> Result<(), DomainError> {
    let marked = field
        .attrs
        .iter()
        .filter_map(attribute_word::<FieldAttribute>)
        .contains(&FieldAttribute::Dispatch);
    match marked {
        true => Err(StaticDispatchProblem::OldAttribute {
            dependency: name.clone(),
        }
        .into()),
        false => Ok(()),
    }
}
