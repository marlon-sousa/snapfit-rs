//! Adapter: reads one field and its snapfit attributes into a dependency declaration.

use itertools::Itertools;
use syn::ext::IdentExt;

use crate::adapters::syntax::{FieldAttribute, FieldDeclaration, attribute_word};
use crate::domain::{
    Accepted, DeclarationProblem, DependencyName, DomainError, DomainErrors, Pipeline,
    StaticDispatchProblem,
};

mod asynchrony;
mod context;
mod deps;
mod error;
mod fallible;
mod field_builder;
mod first_written;
mod implementation;
mod lifecycle;
mod rules;
mod settings;
#[cfg(test)]
mod tests;
mod unenclosed;
mod worded;
mod written;

use field_builder::{FieldBuilder, NamedField};
use lifecycle::lifecycle_attr;
use rules::ensure_unconditional;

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
