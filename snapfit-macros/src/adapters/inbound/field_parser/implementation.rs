//! Adapter: reads `implementation = <type>`, or `implementations = [<type>, ...]`, on a field.

use itertools::Itertools;

use super::super::darling_models::{
    ImplementationKey, ImplementationMeta, ImplementationValue, TypeEntry,
};
use super::rules::attribute_error;
use crate::domain::{
    ArgumentProblem, DependencyName, DomainErrors, Enclosed, EnclosedType, Enclosure,
};

#[cfg(test)]
mod tests;

/// What a field names: one type with `implementation`, or a list of them with `implementations`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum WrittenImplementation {
    One(syn::Type),
    List(Vec<syn::Type>),
}

/// What the container builds for the field, or the types its factory may
/// return, or none when the field leaves both settings out. Every setting
/// written in another shape is refused, every entry of a list that is no
/// type, an empty list, a list given to `implementation`, a single type
/// given to `implementations`, a second setting of either, and both.
pub(super) fn read_implementation(
    name: &DependencyName,
    implementations: Vec<ImplementationMeta>,
) -> Result<Option<WrittenImplementation>, DomainErrors> {
    let ones = implementations.iter().filter(is_one).count();
    let severals = implementations.len() - ones;
    let repeated = [
        (ones > 1).then_some(ArgumentProblem::RepeatedImplementation),
        (severals > 1).then_some(ArgumentProblem::RepeatedImplementations),
        (ones > 0 && severals > 0).then_some(ArgumentProblem::BothImplementationKeys),
    ];
    let (written, problems): (Vec<_>, Vec<_>) = implementations
        .into_iter()
        .map(written_implementation)
        .partition_result();
    let errors = problems
        .into_iter()
        .flatten()
        .chain(repeated.into_iter().flatten())
        .map(|problem| attribute_error(name, problem))
        .collect();
    DomainErrors::check(errors)?;
    Ok(written.into_iter().next())
}

fn is_one(meta: &&ImplementationMeta) -> bool {
    meta.key.is_one()
}

fn written_implementation(
    meta: ImplementationMeta,
) -> Result<WrittenImplementation, Vec<ArgumentProblem>> {
    match (meta.key, meta.value) {
        (ImplementationKey::One, ImplementationValue::One(entry)) => implementation_type(entry)
            .map(WrittenImplementation::One)
            .map_err(|problem| vec![problem]),
        (ImplementationKey::One, ImplementationValue::List(_)) => {
            Err(vec![ArgumentProblem::ListInImplementation])
        }
        (
            ImplementationKey::Several,
            ImplementationValue::One(TypeEntry::Enclosed(EnclosedType {
                written:
                    Enclosed {
                        enclosure: Enclosure::Brackets(brackets),
                        value,
                    },
                ..
            })),
        ) => Err(vec![ArgumentProblem::ImplementationsInBrackets {
            brackets,
            value,
        }]),
        (ImplementationKey::Several, ImplementationValue::One(_)) => {
            Err(vec![ArgumentProblem::ImplementationsWithoutList])
        }
        (ImplementationKey::Several, ImplementationValue::List(entries)) if entries.is_empty() => {
            Err(vec![ArgumentProblem::EmptyImplementationList])
        }
        (ImplementationKey::Several, ImplementationValue::List(entries)) => {
            listed_types(entries).map(WrittenImplementation::List)
        }
    }
}

/// Every type of the list, or the problem of each entry that is none.
fn listed_types(entries: Vec<TypeEntry>) -> Result<Vec<syn::Type>, Vec<ArgumentProblem>> {
    let (types, problems): (Vec<_>, Vec<_>) =
        entries.into_iter().map(listed_type).partition_result();
    match problems.is_empty() {
        true => Ok(types),
        false => Err(problems),
    }
}

/// An entry of `implementations`, whose problem shows the list it belongs in.
fn listed_type(entry: TypeEntry) -> Result<syn::Type, ArgumentProblem> {
    match entry {
        TypeEntry::Bare => Err(ArgumentProblem::BareListedImplementation),
        TypeEntry::Quoted(text) => Err(ArgumentProblem::QuotedListedImplementation(text)),
        TypeEntry::NotAType(written) => Err(ArgumentProblem::NotAListedImplementationType(written)),
        other => implementation_type(other),
    }
}

fn implementation_type(entry: TypeEntry) -> Result<syn::Type, ArgumentProblem> {
    match entry.empty_as_bare() {
        TypeEntry::Type(ty) => Ok(ty),
        TypeEntry::Bare => Err(ArgumentProblem::BareImplementation),
        TypeEntry::Enclosed(written) => {
            Err(ArgumentProblem::ImplementationEnclosed(Box::new(written)))
        }
        TypeEntry::Quoted(text) => Err(ArgumentProblem::QuotedImplementation(text)),
        TypeEntry::NotAType(written) => Err(ArgumentProblem::NotAnImplementationType(written)),
    }
}
