//! Adapter: reads one field and its snapfit attributes into a dependency declaration.

use itertools::Itertools;
use syn::ext::IdentExt;

use super::darling_models::DependencyAttrMeta;
use crate::adapters::syntax::{FieldAttribute, FieldDeclaration, attribute_word};
use crate::domain::{
    Accepted, AttributeProblem, DeclarationProblem, DependencyName, DomainError, DomainErrors,
    Lifecycle, Pipeline, StaticDispatchProblem,
};

mod asynchrony;
mod context;
mod deps;
mod error;
mod fallible;
mod field_builder;
mod first_written;
mod implementation;
mod rules;
mod settings;
#[cfg(test)]
mod tests;
mod worded;
mod written;

use field_builder::{FieldBuilder, LifecycleAttribute, NamedField};
use rules::ensure_unconditional;
use settings::{read_field_attribute, unreadable_field_attribute};

/// The declaration, with the problems that leave it usable, such as a
/// setting written again, or every problem the field's attributes have.
pub(super) fn parse_field(field: &syn::Field) -> Result<Accepted<FieldDeclaration>, DomainErrors> {
    let named = named_field(field)?;
    let mut builder = FieldBuilder::new(&named);
    let read = Pipeline::new()
        .step(check_unconditional)
        .step(read_lifecycle)
        .step(check_old_dispatch)
        .run(&named, &mut builder);
    builder.finish(read)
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
    let Some(Accepted { value, refused }) = lifecycle_attr(&named.field.attrs, &named.name)? else {
        return Ok(());
    };
    builder.attribute = Some(value);
    builder.refused.extend(refused);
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
) -> Result<Option<Accepted<LifecycleAttribute>>, DomainErrors> {
    let matched = attrs
        .iter()
        .filter_map(lifecycle_attribute)
        .at_most_one()
        .map_err(|_| multiple_lifecycles(name))?;
    matched
        .map(|(lifecycle, attr)| read_lifecycle_attribute(name, lifecycle, attr))
        .transpose()
}

/// The field's attribute read, with the settings it refuses beside it, or
/// every problem it has.
fn read_lifecycle_attribute(
    name: &DependencyName,
    lifecycle: Lifecycle,
    attr: &syn::Attribute,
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
