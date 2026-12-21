//! Adapter: what a setting writes in brackets right after its word, read
//! as the setting reads its value after `=`, beside the refusal of the
//! brackets. Plays the role of its parent.

use super::super::darling_models::{EnclosedEntry, TypeEntry};
use super::rules::attribute_error;
use crate::domain::{
    Accepted, ArgumentProblem, DependencyName, DomainErrors, EnclosedList, EnclosedType,
    ListEntries,
};

/// What `read` makes of the setting's value, the one value its brackets
/// hold included, beside the refusal `enclosed` words for the brackets;
/// brackets holding no one value are left to `read`, which refuses them.
pub(super) fn read_unenclosed<T>(
    name: &DependencyName,
    entry: TypeEntry,
    enclosed: fn(Box<EnclosedType>) -> ArgumentProblem,
    read: impl FnOnce(TypeEntry) -> Result<T, DomainErrors>,
) -> Result<Accepted<T>, DomainErrors> {
    match entry.empty_as_bare() {
        TypeEntry::Enclosed(EnclosedEntry {
            written,
            alone: Some(value),
            ..
        }) => {
            let refusal = attribute_error(name, enclosed(Box::new(written)));
            Accepted::after(Some(refusal), read(*value))
        }
        entry => Accepted::after(None, read(entry)),
    }
}

/// The brackets `list` was written in, told to copy the entries they hold
/// when each was `read`, or that they hold an entry the setting does not
/// take, never to copy it.
pub(super) fn worded_for<T>(list: EnclosedList, read: &Result<T, DomainErrors>) -> EnclosedList {
    match read {
        Ok(_) => list,
        Err(_) => EnclosedList {
            entries: ListEntries::Untaken,
            ..list
        },
    }
}
