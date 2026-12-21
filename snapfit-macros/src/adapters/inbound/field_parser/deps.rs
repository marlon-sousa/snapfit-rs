//! Adapter: reads the entries of `deps = [...]` into the field's
//! prerequisites, with the setter each sibling is passed to.

use itertools::{Either, Itertools};
use syn::ext::IdentExt;

use super::super::darling_models::{PrerequisiteEntry, PrerequisiteList, PrerequisiteMeta};
use super::rules::attribute_error;
use crate::adapters::syntax::borrowed_name;
use crate::domain::{
    Accepted, ArgumentProblem, DependencyName, DomainError, DomainErrors, EnclosedList,
    ListEntries, Prerequisite, SetterName,
};

#[cfg(test)]
mod tests;

/// The entries of one field's `deps`, each in the order written.
#[derive(Default)]
#[cfg_attr(test, derive(Debug))]
pub(super) struct Deps {
    pub(super) siblings: Vec<Prerequisite>,
    /// `parent(...)` entries.
    pub(super) parents: Vec<DependencyName>,
    /// The setter each sibling is passed to by a builder, with its span: its
    /// label, or a name borrowed from the sibling's word. A sibling that is
    /// not a word, such as `a::b`, names no field, so it is refused before any
    /// setter is used.
    pub(super) setters: Vec<syn::Ident>,
}

/// The field's `deps`, with the refusal of brackets written right after
/// the word, whose entries are read nonetheless, or every problem, that
/// refusal first.
pub(super) fn read_deps(
    name: &DependencyName,
    PrerequisiteList(entries, enclosed): PrerequisiteList,
) -> Result<Accepted<Deps>, DomainErrors> {
    let read = listed_deps(name, entries);
    let refusal = enclosed.map(|list| attribute_error(name, enclosed_refusal(list, &read)));
    Accepted::after(refusal, read)
}

/// The refusal of the brackets `list` was written in, told to copy its
/// entries only when each reads.
fn enclosed_refusal(list: EnclosedList, read: &Result<Deps, DomainErrors>) -> ArgumentProblem {
    let list = match read {
        Ok(_) => list,
        Err(_) => EnclosedList {
            entries: ListEntries::Untaken,
            ..list
        },
    };
    ArgumentProblem::DepsEnclosed(Box::new(list))
}

fn listed_deps(
    name: &DependencyName,
    entries: Vec<PrerequisiteEntry>,
) -> Result<Deps, DomainErrors> {
    let setters = entries.iter().filter_map(written_setter).collect();
    let read = DomainErrors::collect(entries.into_iter().map(|entry| read_entry(name, entry)))?;
    let (siblings, parents) = read.into_iter().partition_map(Read::into_either);
    Ok(Deps {
        siblings,
        parents,
        setters,
    })
}

/// One entry of `deps`, read.
enum Read {
    Sibling(Prerequisite),
    /// `parent(...)`.
    Parent(DependencyName),
}

impl Read {
    fn into_either(self) -> Either<Prerequisite, DependencyName> {
        match self {
            Read::Sibling(sibling) => Either::Left(sibling),
            Read::Parent(parent) => Either::Right(parent),
        }
    }
}

/// The entry, or its problem as an error of the field `name`.
fn read_entry(name: &DependencyName, entry: PrerequisiteEntry) -> Result<Read, DomainErrors> {
    entry
        .and_then(read_meta)
        .map_err(|problem| attribute_error(name, problem).into())
}

fn read_meta(entry: PrerequisiteMeta) -> Result<Read, ArgumentProblem> {
    match entry {
        PrerequisiteMeta::Parent(parent) => dependency_name(parent).map(Read::Parent),
        sibling => prerequisite(sibling).map(Read::Sibling),
    }
}

fn written_setter(entry: &PrerequisiteEntry) -> Option<syn::Ident> {
    entry.as_ref().ok().and_then(setter)
}

fn setter(entry: &PrerequisiteMeta) -> Option<syn::Ident> {
    match entry {
        PrerequisiteMeta::Sibling { word, .. } => word.as_ref().map(borrowed_name),
        PrerequisiteMeta::Labelled { label, .. } => Some(label.clone()),
        PrerequisiteMeta::Parent(_) => None,
    }
}

fn prerequisite(entry: PrerequisiteMeta) -> Result<Prerequisite, ArgumentProblem> {
    match entry {
        PrerequisiteMeta::Labelled { label, name } => Ok(Prerequisite {
            field: dependency_name(name)?,
            label: Some(SetterName::new(label.unraw().to_string()).map_err(blank)?),
        }),
        other => dependency_name(other.into_name()).map(Prerequisite::new),
    }
}

fn dependency_name(text: String) -> Result<DependencyName, ArgumentProblem> {
    DependencyName::new(text).map_err(blank)
}

fn blank(_: DomainError) -> ArgumentProblem {
    ArgumentProblem::BlankName
}
