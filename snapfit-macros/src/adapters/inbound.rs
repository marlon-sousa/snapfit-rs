//! Adapter: reads the user's struct, through syn and darling, into a container
//! declaration, and the item `#[snapfit::static_dispatch]` is on into a
//! dispatch attribute.

mod build_setting;
mod container_builder;
mod container_settings;
mod context_type;
mod darling_models;
mod dispatch_declarations;
mod dispatched_trait;
mod field_parser;
mod runtime_path;
mod type_inspector;

#[cfg(test)]
mod tests;

use proc_macro2::TokenStream;

pub(crate) use dispatched_trait::read_dispatch_attribute;
pub(crate) use runtime_path::readable_runtime_path;

use derive_new::new;

use crate::adapters::syntax::{
    Declaration, FieldDeclaration, ReadableParts, is_container_attribute,
};
use crate::domain::{DeclarationProblem, DomainErrors, Pipeline};
use container_builder::ContainerBuilder;
use container_settings::{container_problem, container_settings};
use darling_models::{ContainerAttrMeta, UnreadableAttribute};
use dispatch_declarations::{read_dispatch_declarations, read_readable_dispatch_declarations};

/// `#[container(args)]` on `item`.
pub(crate) fn parse_attribute(
    args: TokenStream,
    item: &syn::ItemStruct,
) -> Result<Declaration, DomainErrors> {
    Pipeline::new()
        .step(read_settings)
        .step(read_dispatch)
        .step(read_fields)
        .process(
            &WrittenContainer::new(args, item),
            ContainerBuilder::new(item),
        )?
        .build()
}

/// The macro's arguments and the struct it is on, as the user wrote them.
#[derive(new)]
struct WrittenContainer<'a> {
    args: TokenStream,
    item: &'a syn::ItemStruct,
}

fn read_settings(
    written: &WrittenContainer<'_>,
    builder: &mut ContainerBuilder<'_>,
) -> Result<(), DomainErrors> {
    let meta = container_meta(written.args.clone(), &written.item.attrs)?;
    builder.settings = container_settings(&meta)?;
    Ok(())
}

fn read_dispatch(
    written: &WrittenContainer<'_>,
    builder: &mut ContainerBuilder<'_>,
) -> Result<(), DomainErrors> {
    builder.dispatch = read_dispatch_declarations(&written.item.attrs)?;
    Ok(())
}

fn read_fields(
    written: &WrittenContainer<'_>,
    builder: &mut ContainerBuilder<'_>,
) -> Result<(), DomainErrors> {
    builder.dependencies = parse_fields(&written.item.fields)?;
    Ok(())
}

/// The [`ReadableParts`] of `item`.
pub(crate) fn read_readable_parts(item: &syn::ItemStruct) -> ReadableParts {
    let dispatch = read_readable_dispatch_declarations(&item.attrs);
    let fields = item
        .fields
        .iter()
        .map(field_parser::parse_field)
        .filter_map(Result::ok)
        .collect();
    ReadableParts::new(dispatch.declarations, dispatch.extensions, fields)
}

/// The settings are the macro's own arguments; another `#[container]` left
/// on the struct is a second declaration.
fn container_meta(
    args: TokenStream,
    attrs: &[syn::Attribute],
) -> Result<ContainerAttrMeta, DomainErrors> {
    if attrs.iter().any(is_container_attribute) {
        Err(DeclarationProblem::MultipleContainerAttributes)?;
    }
    ContainerAttrMeta::from_tokens(args).map_err(unreadable_container_attribute)
}

/// The attribute's problem, then each setting written again, then the
/// problems of each setting that reads on its own.
fn unreadable_container_attribute(
    unreadable: UnreadableAttribute<ContainerAttrMeta>,
) -> DomainErrors {
    let UnreadableAttribute {
        problem,
        repeated,
        settings,
    } = unreadable;
    let found = settings.iter().map(container_settings);
    let rest = found.filter_map(Result::err).flatten();
    let repeated = repeated.into_iter().map(container_problem);
    DomainErrors::new(container_problem(problem), repeated.chain(rest).collect())
}

fn parse_fields(fields: &syn::Fields) -> Result<Vec<FieldDeclaration>, DomainErrors> {
    match fields {
        syn::Fields::Named(named) => {
            DomainErrors::collect(named.named.iter().map(field_parser::parse_field))
        }
        syn::Fields::Unit => Ok(Vec::new()),
        syn::Fields::Unnamed(_) => Err(DeclarationProblem::TupleStruct)?,
    }
}
