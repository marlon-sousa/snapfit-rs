//! Adapter: reads the user's struct, through syn and darling, into a container
//! declaration, and the item `#[snapfit::static_dispatch]` is on into a
//! dispatch attribute.

mod brackets;
mod build_setting;
mod container_attribute;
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
mod test_support;
#[cfg(test)]
mod tests;

use proc_macro2::TokenStream;

pub(crate) use container_attribute::{OtherContainer, other_containers};
pub(crate) use dispatched_trait::read_dispatch_attribute;
pub(crate) use runtime_path::readable_runtime_path;
#[cfg(test)]
pub(crate) use test_support::parsed_attribute;

use derive_new::new;

use itertools::Itertools;

use crate::adapters::syntax::{Declaration, FieldDeclaration, ReadableParts};
use crate::domain::{
    Accepted, DeclarationProblem, DomainErrors, Pipeline, PlannedPositions, SettingList,
    SettingPosition,
};
use container_attribute::read_container_settings;
use container_builder::ContainerBuilder;
use darling_models::{ContainerAttrMeta, Placed, read_alone, written_settings};
use dispatch_declarations::{read_dispatch_declarations, read_readable_dispatch_declarations};

/// `#[container(args)]` on `item`, with the problems that leave it readable,
/// such as a setting written again, or every problem it has.
pub(crate) fn parse_attribute(
    args: TokenStream,
    item: &syn::ItemStruct,
) -> Result<Accepted<Declaration>, DomainErrors> {
    let mut builder = ContainerBuilder::new(item);
    let read = Pipeline::new()
        .step(read_settings)
        .step(read_dispatch)
        .step(read_fields)
        .run(&WrittenContainer::new(args, item), &mut builder);
    builder.finish(read)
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
    let (settings, refused) =
        read_container_settings(written.args.clone(), &written.item.attrs)?.into_parts();
    builder.settings = settings;
    builder.refused.extend(refused);
    let alone = settings_alone(written.args.clone());
    builder.concurrency_position =
        position_of(&alone, |setting| setting.concurrent_build.is_some());
    builder.planned_positions = PlannedPositions::new(
        position_of(&alone, |setting| setting.parent.is_some()),
        position_of(&alone, |setting| setting.introspection.is_some()),
    );
    Ok(())
}

/// Each setting that reads, alone and at its place.
fn settings_alone(args: TokenStream) -> Vec<Placed<ContainerAttrMeta>> {
    let written = written_settings(args, SettingList::Container).unwrap_or_default();
    written.settings.iter().filter_map(read_alone).collect()
}

/// Where the setting that `writes` finds is written among the settings,
/// when they can be counted, for a policy's refusal of it to point at.
fn position_of(
    settings: &[Placed<ContainerAttrMeta>],
    writes: fn(&ContainerAttrMeta) -> bool,
) -> Option<SettingPosition> {
    settings
        .iter()
        .find(|setting| writes(&setting.value))?
        .place
        .position()
}

fn read_dispatch(
    written: &WrittenContainer<'_>,
    builder: &mut ContainerBuilder<'_>,
) -> Result<(), DomainErrors> {
    builder.dispatch = read_dispatch_declarations(&written.item.attrs)?;
    Ok(())
}

/// Every field read, each refusal that leaves one readable kept beside
/// the problems of the others.
fn read_fields(
    written: &WrittenContainer<'_>,
    builder: &mut ContainerBuilder<'_>,
) -> Result<(), DomainErrors> {
    let (read, failed): (Vec<_>, Vec<_>) = parse_fields(&written.item.fields)?
        .into_iter()
        .partition_result();
    let (dependencies, refused): (Vec<_>, Vec<_>) =
        read.into_iter().map(Accepted::into_parts).unzip();
    builder.dependencies = dependencies;
    builder.refused.extend(refused.into_iter().flatten());
    DomainErrors::check(failed.into_iter().flatten().collect())
}

/// The [`ReadableParts`] of `item`.
pub(crate) fn read_readable_parts(item: &syn::ItemStruct) -> ReadableParts {
    let dispatch = read_readable_dispatch_declarations(&item.attrs);
    let fields = item
        .fields
        .iter()
        .map(field_parser::parse_field)
        .filter_map(Result::ok)
        .map(Accepted::into_value)
        .collect();
    ReadableParts::new(dispatch.declarations, dispatch.extensions, fields)
}

/// Each field read, or why it is not, or why the struct has no fields to read.
fn parse_fields(fields: &syn::Fields) -> Result<Vec<ReadField>, DomainErrors> {
    match fields {
        syn::Fields::Named(named) => {
            Ok(named.named.iter().map(field_parser::parse_field).collect())
        }
        syn::Fields::Unit => Ok(Vec::new()),
        syn::Fields::Unnamed(_) => Err(DeclarationProblem::TupleStruct)?,
    }
}

/// A field read, with the problems that leave it readable, or every problem.
type ReadField = Result<Accepted<FieldDeclaration>, DomainErrors>;
