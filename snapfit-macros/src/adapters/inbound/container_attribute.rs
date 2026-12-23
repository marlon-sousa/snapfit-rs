//! Adapter: reads the arguments of `#[container(...)]` into the container's
//! settings, each problem at the setting it is about, and a setting written
//! again refused beside the rest; and the problems of the settings of any
//! other `#[container]`. Plays the role of its parent.

use itertools::Itertools;
use proc_macro2::TokenStream;

use super::container_settings::{ContainerSettings, container_problem, container_settings};
use super::darling_models::{
    ContainerAttrMeta, Placed, ReadAttribute, Repeats, UnreadableAttribute, Written,
    WrittenSetting, read_alone, without_repeats, written_settings,
};
use crate::adapters::syntax::{ContainerPaths, attribute_arguments};
use crate::domain::{
    Accepted, ArgumentProblem, DeclarationProblem, DomainError, DomainErrors, SettingList,
    SettingPlace,
};

/// The settings, with the problems that leave them readable, such as a
/// setting written again, or every problem they have: a second
/// `#[container]`, then the problems of the arguments, then those of each
/// setting read alone, then the problems that leave the settings readable.
pub(super) fn read_container_settings(
    args: TokenStream,
    attrs: &[syn::Attribute],
) -> Result<Accepted<ContainerSettings>, DomainErrors> {
    let Written {
        settings, shapes, ..
    } = written_settings(args.clone(), SettingList::Container).unwrap_or_default();
    let Repeats { kept, again, .. } = without_repeats(&settings, &shapes);
    let (alone, mut refused) = problems_alone(&kept);
    let paths = ContainerPaths::of(&args, attrs);
    let (meta, repeated) = container_meta(args);
    refused.extend(repeated);
    refused.extend(again.iter().filter_map(read_alone).flat_map(every_problem));
    let meta = DomainErrors::join(single_declaration(attrs, &paths), meta, |(), meta| meta);
    let meta = DomainErrors::join(meta, alone, |meta, ()| meta);
    Accepted::of(meta.and_then(read_settings), refused)
}

/// The arguments of another `#[container]` of the struct, and the problems
/// of their settings, which it always has.
pub(crate) struct OtherContainer {
    pub(crate) args: TokenStream,
    pub(crate) problems: DomainErrors,
}

/// Each other `#[container]` of `item` whose settings have problems, so that
/// they are reported beside the refusal of the attribute itself.
pub(crate) fn other_containers(
    item: &syn::ItemStruct,
    paths: &ContainerPaths,
) -> Vec<OtherContainer> {
    item.attrs
        .iter()
        .filter(|attr| paths.reach(attr))
        .filter_map(refused_container)
        .collect()
}

fn refused_container(attr: &syn::Attribute) -> Option<OtherContainer> {
    let args = attribute_arguments(attr);
    let read = read_container_settings(args.clone(), &[]).and_then(Accepted::finish);
    read.err().map(|problems| OtherContainer { args, problems })
}

/// The settings are the macro's own arguments, with the refusal of each
/// setting written again when they read; when they do not, those refusals
/// are among their problems.
fn container_meta(
    args: TokenStream,
) -> (Result<ContainerAttrMeta, DomainErrors>, Vec<DomainError>) {
    match ContainerAttrMeta::from_tokens(args) {
        Ok(ReadAttribute {
            settings, repeated, ..
        }) => (Ok(settings), repeated.into_iter().map(refused_at).collect()),
        Err(unreadable) => (Err(unreadable_container_attribute(unreadable)), Vec::new()),
    }
}

/// Another `#[container]` left on the struct is a second declaration.
fn single_declaration(
    attrs: &[syn::Attribute],
    paths: &ContainerPaths,
) -> Result<(), DomainErrors> {
    match attrs.iter().any(|attr| paths.reach(attr)) {
        true => Err(DeclarationProblem::MultipleContainerAttributes)?,
        false => Ok(()),
    }
}

/// The settings that read; the refusals inside them are found, at their
/// places, by `problems_alone`.
fn read_settings(meta: ContainerAttrMeta) -> Result<ContainerSettings, DomainErrors> {
    container_settings(&meta).map(Accepted::into_value)
}

/// The problems of each setting that reads alone, at that setting, apart
/// from those that leave it readable. Arguments that do not read are
/// `container_meta`'s problem.
fn problems_alone(kept: &[WrittenSetting]) -> (Result<(), DomainErrors>, Vec<DomainError>) {
    let alone = kept.iter().filter_map(read_alone::<ContainerAttrMeta>);
    let (read, failed): (Vec<_>, Vec<_>) = alone.map(checked_alone).partition_result();
    let failed = DomainErrors::check(failed.into_iter().flatten().collect());
    (failed, read.into_iter().flatten().collect())
}

/// The refusals that leave the setting readable, or every problem it has,
/// at the setting.
fn checked_alone(setting: Placed<ContainerAttrMeta>) -> Result<Vec<DomainError>, DomainErrors> {
    let place = setting.place;
    let locate = |error| place.locate(error, SettingPlace::Container);
    match container_settings(&setting.value) {
        Ok(Accepted { refused, .. }) => Ok(refused.into_iter().map(locate).collect()),
        Err(errors) => Err(errors.map(locate)),
    }
}

/// Every problem of a copy written again, at it: none of them stops the
/// rest, since the copy is not read.
fn every_problem(copy: Placed<ContainerAttrMeta>) -> Vec<DomainError> {
    match checked_alone(copy) {
        Ok(refused) => refused,
        Err(errors) => errors.into_iter().collect(),
    }
}

/// Each of the attribute's problems, then each setting written again, at it. The
/// problems of the settings that read are `problems_alone`'s.
fn unreadable_container_attribute(
    unreadable: UnreadableAttribute<ContainerAttrMeta>,
) -> DomainErrors {
    let UnreadableAttribute {
        problem, further, ..
    } = unreadable;
    let further = further.into_iter().map(refused_at);
    DomainErrors::new(refused_at(problem), further.collect())
}

fn refused_at(refusal: Placed<ArgumentProblem>) -> DomainError {
    refusal
        .place
        .locate(container_problem(refusal.value), SettingPlace::Container)
}
