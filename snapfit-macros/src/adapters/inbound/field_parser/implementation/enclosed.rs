//! Adapter: the types `implementations` writes in brackets right after
//! its word, read as the entries of a list after `=`, beside the refusal
//! of the brackets. Plays the role of its parent.

use super::super::super::darling_models::{EnclosedEntry, TypeEntry};
use super::super::rules::attribute_error;
use super::super::unenclosed::worded_for;
use super::{WrittenImplementation, listed_types};
use crate::domain::{
    Accepted, ArgumentProblem, DependencyName, DomainErrors, EnclosedList, EnclosedType, Enclosure,
    ListEntries, SuggestedType,
};

/// The types square brackets or braces right after `implementations`
/// hold, read as a list after `=` reads them when `listed` holds them,
/// beside the refusal of the brackets; brackets holding no such list, and
/// parentheses, which take no list, are only refused.
pub(super) fn enclosed_types(
    name: &DependencyName,
    EnclosedEntry { written, .. }: EnclosedEntry,
    listed: Option<Vec<TypeEntry>>,
) -> Result<Accepted<WrittenImplementation>, DomainErrors> {
    let EnclosedType { written, suggested } = written;
    let refused = match (written.enclosure, listed) {
        (Enclosure::Parentheses, _) => ArgumentProblem::ImplementationsWithoutList,
        (Enclosure::Brackets(_), Some(listed)) => {
            let entries = ListEntries::Written(written.value.clone());
            return listed_in(name, EnclosedList { written, entries }, listed);
        }
        (Enclosure::Brackets(_), None) => {
            let entries = match suggested {
                SuggestedType::NoType if !written.value.is_empty() => ListEntries::Untaken,
                SuggestedType::NoType
                | SuggestedType::One(_)
                | SuggestedType::Several(_)
                | SuggestedType::Array(_) => ListEntries::Written(written.value.clone()),
            };
            enclosed(EnclosedList { written, entries })
        }
    };
    Err(attribute_error(name, refused))?
}

/// The entries `listed` of the list brackets right after
/// `implementations` hold, read as those of a list after `=`, beside the
/// refusal of the brackets `list` was written in, which is told to copy
/// them only when each is a type it takes.
pub(super) fn listed_in(
    name: &DependencyName,
    list: EnclosedList,
    listed: Vec<TypeEntry>,
) -> Result<Accepted<WrittenImplementation>, DomainErrors> {
    let read = listed_types(name, listed).map(WrittenImplementation::List);
    let refusal = attribute_error(name, enclosed(worded_for(list, &read)));
    Accepted::after(Some(refusal), read)
}

fn enclosed(list: EnclosedList) -> ArgumentProblem {
    ArgumentProblem::ImplementationsEnclosed(Box::new(list))
}
