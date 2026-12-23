//! Adapter: reads `field_defaults(...)` on `#[container]`, each of its
//! settings apart from the others, so that each problem points at the
//! setting inside it that it is about.

use super::build_setting::{LeafBuild, leaf_build};
use super::container_settings::container_problem;
use super::darling_models::{
    BooleanMeta, FieldDefaultSettingsMeta, FieldDefaultsMeta, OneByOne, Place, Placed,
    read_one_by_one,
};
use crate::domain::{
    Accepted, ArgumentProblem, BooleanProblem, DomainError, DomainErrors, Execution, Fallibility,
    FieldDefaults, FieldDefaultsProblem, Pipeline, SettingPlace, SettingPosition,
};

#[cfg(test)]
mod tests;

/// What `field_defaults(...)` says, with the function its `leaf_build =
/// constructor(...)` names as the user wrote it.
#[derive(Debug, Default, PartialEq)]
pub(super) struct WrittenFieldDefaults {
    pub(super) defaults: FieldDefaults,
    pub(super) leaf_ident: Option<syn::Ident>,
}

/// The container's field defaults, none when it writes no `field_defaults`,
/// with the problems that leave them readable, such as a setting written
/// again inside them, or every problem they have.
pub(super) fn field_defaults(
    meta: Option<&FieldDefaultsMeta>,
) -> Result<Accepted<WrittenFieldDefaults>, DomainErrors> {
    let problem = match meta {
        None => return Ok(Accepted::new(WrittenFieldDefaults::default(), Vec::new())),
        Some(FieldDefaultsMeta::List(list)) => return read_list(list),
        Some(FieldDefaultsMeta::Bare) => ArgumentProblem::FieldDefaults(FieldDefaultsProblem::Bare),
        Some(FieldDefaultsMeta::Assigned) => {
            ArgumentProblem::FieldDefaults(FieldDefaultsProblem::Assigned)
        }
        Some(FieldDefaultsMeta::InBrackets(brackets)) => {
            ArgumentProblem::FieldDefaults(FieldDefaultsProblem::InBrackets(*brackets))
        }
    };
    Err(container_problem(problem))?
}

/// What the settings of one piece of `field_defaults` say, each absent when
/// that piece does not write it.
#[derive(Default)]
struct Settings {
    leaf: Option<LeafBuild>,
    execution: Option<Execution>,
    fallibility: Option<Fallibility>,
}

/// Every setting, each checked alone; the first of each name gives its
/// value, and a copy written again is refused, with its own problems,
/// beside it. A list with nothing written in it is refused.
fn read_list(list: &syn::MetaList) -> Result<Accepted<WrittenFieldDefaults>, DomainErrors> {
    if list.tokens.is_empty() {
        Err(container_problem(ArgumentProblem::FieldDefaults(
            FieldDefaultsProblem::Empty,
        )))?;
    }
    let OneByOne {
        read,
        refused,
        copies,
        repeated,
    } = read_one_by_one::<FieldDefaultSettingsMeta>(list.tokens.clone())
        .map_err(container_problem)?;
    let read = DomainErrors::collect(read.iter().map(checked));
    let refused = DomainErrors::check(refused.into_iter().map(refusal).collect());
    let read = DomainErrors::join(read, refused, |read, ()| read);
    let repeated = repeated.into_iter().map(refusal);
    let copies = copies.iter().map(checked).filter_map(Result::err).flatten();
    Accepted::of(
        read.map(first_of_each_name),
        repeated.chain(copies).collect(),
    )
}

/// The defaults the first setting of each name gives.
fn first_of_each_name(read: Vec<Settings>) -> WrittenFieldDefaults {
    written(read.into_iter().fold(Settings::default(), first_of_each))
}

fn first_of_each(first: Settings, next: Settings) -> Settings {
    Settings {
        leaf: first.leaf.or(next.leaf),
        execution: first.execution.or(next.execution),
        fallibility: first.fallibility.or(next.fallibility),
    }
}

fn written(settings: Settings) -> WrittenFieldDefaults {
    let LeafBuild { constructor, ident } = settings.leaf.unwrap_or_default();
    let mut defaults = FieldDefaults::new();
    defaults.leaf = constructor;
    defaults.execution = settings.execution;
    defaults.fallibility = settings.fallibility;
    WrittenFieldDefaults {
        defaults,
        leaf_ident: ident,
    }
}

/// A setting that does not read, or is written again, at its place.
fn refusal(refused: Placed<ArgumentProblem>) -> DomainError {
    refused
        .place
        .locate(container_problem(refused.value), inside_field_defaults)
}

/// One setting read alone, checked, each problem at its place.
fn checked(setting: &Placed<FieldDefaultSettingsMeta>) -> Result<Settings, DomainErrors> {
    let place = setting.place;
    Pipeline::new()
        .step(read_leaf_build)
        .step(read_async)
        .step(read_fallible)
        .process(&setting.value, Settings::default())
        .map_err(|errors| located(errors, place))
}

/// Every error, about the setting at `place` inside `field_defaults`.
fn located(errors: DomainErrors, place: Place) -> DomainErrors {
    errors.map(|error| place.locate(error, inside_field_defaults))
}

fn read_leaf_build(
    meta: &FieldDefaultSettingsMeta,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    settings.leaf = meta
        .leaf_build
        .clone()
        .map(Some)
        .map(leaf_build)
        .transpose()?;
    Ok(())
}

fn read_async(
    meta: &FieldDefaultSettingsMeta,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    settings.execution = meta.is_async.clone().map(execution_of).transpose()?;
    Ok(())
}

fn read_fallible(
    meta: &FieldDefaultSettingsMeta,
    settings: &mut Settings,
) -> Result<(), DomainErrors> {
    settings.fallibility = meta.fallible.clone().map(fallibility_of).transpose()?;
    Ok(())
}

fn execution_of(setting: BooleanMeta) -> Result<Execution, DomainError> {
    let problem = match setting {
        BooleanMeta::True(_) => return Ok(Execution::Async),
        BooleanMeta::False => return Ok(Execution::Sync),
        BooleanMeta::Bare => ArgumentProblem::Boolean(BooleanProblem::BareDefaultAsync),
        BooleanMeta::Enclosed(enclosure) => {
            ArgumentProblem::Boolean(BooleanProblem::AsyncEnclosed(enclosure))
        }
        BooleanMeta::NotABoolean(written) => {
            ArgumentProblem::Boolean(BooleanProblem::NotAnAsyncValue(written))
        }
    };
    Err(container_problem(problem))
}

fn fallibility_of(setting: BooleanMeta) -> Result<Fallibility, DomainError> {
    let problem = match setting {
        BooleanMeta::True(_) => return Ok(Fallibility::Fallible),
        BooleanMeta::False => return Ok(Fallibility::Infallible),
        BooleanMeta::Bare => ArgumentProblem::Boolean(BooleanProblem::BareDefaultFallible),
        BooleanMeta::Enclosed(enclosure) => {
            ArgumentProblem::Boolean(BooleanProblem::FallibleEnclosed(enclosure))
        }
        BooleanMeta::NotABoolean(written) => {
            ArgumentProblem::Boolean(BooleanProblem::NotAFallibleValue(written))
        }
    };
    Err(container_problem(problem))
}

/// The setting at `inner` inside `field_defaults`, wherever that is.
fn inside_field_defaults(inner: SettingPosition) -> SettingPlace {
    SettingPlace::FieldDefaults { outer: None, inner }
}
