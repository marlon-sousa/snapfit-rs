//! Adapter: reads `implementation = <type>`, or `implementations = [<type>, ...]`, on a field.

use itertools::Itertools;

use super::super::darling_models::{
    EnclosedEntry, ImplementationKey, ImplementationMeta, ImplementationValue, TypeEntry,
};
use super::first_written::first_written;
use super::rules::attribute_error;
use super::unenclosed::read_unenclosed;
use crate::domain::{
    Accepted, ArgumentProblem, DependencyName, DomainErrors, Enclosed, EnclosedList, EnclosedType,
    Enclosure, ListEntries,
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

/// What one setting names, with the refusal of brackets right after its
/// word whose types were read nonetheless, or its problems, about the
/// field.
fn written_implementation(
    name: &DependencyName,
    meta: ImplementationMeta,
) -> Result<Accepted<WrittenImplementation>, DomainErrors> {
    let refused = match (meta.key, meta.value) {
        (ImplementationKey::One, ImplementationValue::One(entry)) => {
            let read = |entry| one_implementation(name, entry);
            return read_unenclosed(name, entry, ArgumentProblem::ImplementationEnclosed, read);
        }
        (ImplementationKey::One, ImplementationValue::List(_)) => {
            ArgumentProblem::ListInImplementation
        }
        (
            ImplementationKey::Several,
            ImplementationValue::One(TypeEntry::Enclosed(EnclosedEntry {
                written:
                    EnclosedType {
                        written:
                            written @ Enclosed {
                                enclosure: Enclosure::Brackets(_),
                                ..
                            },
                        ..
                    },
                listed,
                ..
            })),
        ) => {
            let entries = ListEntries::Written(written.value.clone());
            let list = EnclosedList { written, entries };
            match listed {
                Some(listed) => return enclosed_types(name, list, listed),
                None => ArgumentProblem::ImplementationsEnclosed(Box::new(list)),
            }
        }
        (
            ImplementationKey::Several,
            ImplementationValue::EnclosedList {
                list,
                listed: Some(listed),
            },
        ) => return enclosed_types(name, list, listed),
        (ImplementationKey::Several, ImplementationValue::EnclosedList { list, listed: None }) => {
            ArgumentProblem::ImplementationsEnclosed(Box::new(list))
        }
        (ImplementationKey::One, ImplementationValue::EnclosedList { list, .. }) => {
            ArgumentProblem::ImplementationEnclosedList(Box::new(list))
        }
        (ImplementationKey::Several, ImplementationValue::One(_)) => {
            ArgumentProblem::ImplementationsWithoutList
        }
        (ImplementationKey::Several, ImplementationValue::List(entries)) if entries.is_empty() => {
            ArgumentProblem::EmptyImplementationList
        }
        (ImplementationKey::Several, ImplementationValue::List(entries)) => {
            return Accepted::after(
                None,
                listed_types(name, entries).map(WrittenImplementation::List),
            );
        }
    };
    Err(attribute_error(name, refused))?
}

fn one_implementation(
    name: &DependencyName,
    entry: TypeEntry,
) -> Result<WrittenImplementation, DomainErrors> {
    let ty = implementation_type(entry).map_err(|problem| attribute_error(name, problem))?;
    Ok(WrittenImplementation::One(ty))
}

/// The types `implementations` lists in brackets right after its word,
/// read as those of a list after `=`, beside the refusal of the brackets
/// `list` was written in, which is told to copy them only when each is a
/// type it takes.
fn enclosed_types(
    name: &DependencyName,
    list: EnclosedList,
    listed: Vec<TypeEntry>,
) -> Result<Accepted<WrittenImplementation>, DomainErrors> {
    let read = listed_types(name, listed).map(WrittenImplementation::List);
    let list = match read {
        Ok(_) => list,
        Err(_) => EnclosedList {
            entries: ListEntries::Untaken,
            ..list
        },
    };
    let refusal = attribute_error(
        name,
        ArgumentProblem::ImplementationsEnclosed(Box::new(list)),
    );
    Accepted::after(Some(refusal), read)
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
        TypeEntry::Enclosed(EnclosedEntry { written, .. }) => {
            Err(ArgumentProblem::ImplementationEnclosed(Box::new(written)))
        }
        TypeEntry::Quoted(text) => Err(ArgumentProblem::QuotedImplementation(text)),
        TypeEntry::NotAType(written) => Err(ArgumentProblem::NotAnImplementationType(written)),
    }
}
