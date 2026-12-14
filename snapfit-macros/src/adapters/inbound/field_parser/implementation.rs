//! Adapter: reads `implementation = <type>`, or `implementations = [<type>, ...]`, on a field.

use itertools::Itertools;

use super::super::darling_models::{
    ImplementationKey, ImplementationMeta, ImplementationValue, TypeEntry,
};
use super::first_written::first_written;
use super::rules::attribute_error;
use crate::domain::{
    Accepted, ArgumentProblem, DependencyName, DomainErrors, Enclosed, EnclosedList, EnclosedType,
    Enclosure, ListEntries, SuggestedType,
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
/// given to `implementations`, a second setting of either, beside the rest,
/// and both.
pub(super) fn read_implementation(
    name: &DependencyName,
    implementations: Vec<ImplementationMeta>,
) -> Result<Accepted<Option<WrittenImplementation>>, DomainErrors> {
    let (ones, severals): (Vec<_>, Vec<_>) = implementations.into_iter().partition(is_one);
    let both = !ones.is_empty() && !severals.is_empty();
    let read = |meta| written_implementation(name, meta);
    let one = first_written(
        ones,
        read,
        attribute_error(name, ArgumentProblem::RepeatedImplementation),
    );
    let several = first_written(
        severals,
        read,
        attribute_error(name, ArgumentProblem::RepeatedImplementations),
    );
    let read = Accepted::join(one, several, Option::or);
    match both {
        true => Err(Accepted::blocked_by(
            read,
            attribute_error(name, ArgumentProblem::BothImplementationKeys),
        )),
        false => read,
    }
}

fn is_one(meta: &ImplementationMeta) -> bool {
    meta.key.is_one()
}

/// What one setting names, or its problems, about the field.
fn written_implementation(
    name: &DependencyName,
    meta: ImplementationMeta,
) -> Result<WrittenImplementation, DomainErrors> {
    let refused = match (meta.key, meta.value) {
        (ImplementationKey::One, ImplementationValue::One(entry)) => {
            return Ok(WrittenImplementation::One(
                implementation_type(entry).map_err(|problem| attribute_error(name, problem))?,
            ));
        }
        (ImplementationKey::One, ImplementationValue::List(_)) => {
            ArgumentProblem::ListInImplementation
        }
        (
            ImplementationKey::Several,
            ImplementationValue::One(TypeEntry::Enclosed(EnclosedType {
                written:
                    written @ Enclosed {
                        enclosure: Enclosure::Brackets(_),
                        ..
                    },
                suggested,
            })),
        ) => ArgumentProblem::ImplementationsEnclosed(Box::new(EnclosedList {
            entries: match suggested {
                SuggestedType::NoType if !written.value.is_empty() => ListEntries::Untaken,
                SuggestedType::NoType
                | SuggestedType::One(_)
                | SuggestedType::Several(_)
                | SuggestedType::Array(_) => ListEntries::Written(written.value.clone()),
            },
            written,
        })),
        (ImplementationKey::Several, ImplementationValue::EnclosedList(list)) => {
            ArgumentProblem::ImplementationsEnclosed(Box::new(list))
        }
        (ImplementationKey::One, ImplementationValue::EnclosedList(list)) => {
            ArgumentProblem::ImplementationEnclosedList(Box::new(list))
        }
        (ImplementationKey::Several, ImplementationValue::One(_)) => {
            ArgumentProblem::ImplementationsWithoutList
        }
        (ImplementationKey::Several, ImplementationValue::List(entries)) if entries.is_empty() => {
            ArgumentProblem::EmptyImplementationList
        }
        (ImplementationKey::Several, ImplementationValue::List(entries)) => {
            return listed_types(name, entries).map(WrittenImplementation::List);
        }
    };
    Err(attribute_error(name, refused))?
}

/// Every type of the list, or the problem of each entry that is none.
fn listed_types(
    name: &DependencyName,
    entries: Vec<TypeEntry>,
) -> Result<Vec<syn::Type>, DomainErrors> {
    let (types, problems): (Vec<_>, Vec<_>) =
        entries.into_iter().map(listed_type).partition_result();
    let errors = problems
        .into_iter()
        .map(|problem| attribute_error(name, problem));
    DomainErrors::check(errors.collect())?;
    Ok(types)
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
