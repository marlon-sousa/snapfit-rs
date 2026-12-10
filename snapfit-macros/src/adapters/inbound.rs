//! Adapter: reads the user's struct, through syn and darling, into a container
//! declaration, and the item `#[snapfit::static_dispatch]` is on into a
//! dispatch attribute.

mod brackets;
mod build_setting;
mod container_builder;
mod container_settings;
mod context_type;
mod darling_models;
mod dispatch_declarations;
mod dispatched_trait;
mod field_defaults;
mod field_parser;
mod runtime_path;
mod type_inspector;
mod type_key;
mod unread_type;

#[cfg(test)]
mod tests;

use proc_macro2::TokenStream;

pub(crate) use dispatched_trait::read_dispatch_attribute;
pub(crate) use runtime_path::readable_runtime_path;

use derive_new::new;

use crate::adapters::syntax::{
    Declaration, FieldDeclaration, ReadableParts, is_container_attribute,
};
use crate::domain::{
    ArgumentProblem, DeclarationProblem, DomainError, DomainErrors, Pipeline, SettingPlace,
    SettingPosition,
};
use container_builder::ContainerBuilder;
use container_settings::{container_problem, container_settings};
use darling_models::{
    ContainerAttrMeta, Placed, UnreadableAttribute, read_alone, written_settings,
};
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

/// The settings read together, once each is checked alone, so that each of
/// its problems points at it.
fn read_settings(
    written: &WrittenContainer<'_>,
    builder: &mut ContainerBuilder<'_>,
) -> Result<(), DomainErrors> {
    let meta = container_meta(written.args.clone(), &written.item.attrs);
    let alone = DomainErrors::check(problems_alone(written.args.clone()));
    let meta = DomainErrors::join(meta, alone, |meta, ()| meta)?;
    builder.settings = container_settings(&meta)?;
    builder.concurrency_position = concurrency_position(written.args.clone());
    Ok(())
}

/// Where `concurrent_build` is written among the settings, when they can be
/// counted, for a policy's refusal of it to point at.
fn concurrency_position(args: TokenStream) -> Option<SettingPosition> {
    let written = written_settings(args).ok()?;
    written
        .iter()
        .filter_map(read_alone::<ContainerAttrMeta>)
        .find(writes_concurrency)?
        .place
        .position()
}

fn writes_concurrency(setting: &Placed<ContainerAttrMeta>) -> bool {
    setting.value.concurrent_build.is_some()
}

/// The problems of each setting that reads alone, at that setting. Arguments
/// that do not read are `container_meta`'s problem.
fn problems_alone(args: TokenStream) -> Vec<DomainError> {
    let written = written_settings(args).unwrap_or_default();
    let alone = written.iter().filter_map(read_alone::<ContainerAttrMeta>);
    alone.flat_map(setting_problems).collect()
}

fn setting_problems(setting: Placed<ContainerAttrMeta>) -> Vec<DomainError> {
    let found = container_settings(&setting.value)
        .err()
        .into_iter()
        .flatten();
    found
        .map(|error| setting.place.locate(error, SettingPlace::Container))
        .collect()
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

/// Each of the attribute's problems, then each setting written again, at it. The
/// problems of the settings that read are `problems_alone`'s.
fn unreadable_container_attribute(
    unreadable: UnreadableAttribute<ContainerAttrMeta>,
) -> DomainErrors {
    let UnreadableAttribute {
        problem, further, ..
    } = unreadable;
    let further = further.into_iter().map(refused);
    DomainErrors::new(refused(problem), further.collect())
}

fn refused(refusal: Placed<ArgumentProblem>) -> DomainError {
    refusal
        .place
        .locate(container_problem(refusal.value), SettingPlace::Container)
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
