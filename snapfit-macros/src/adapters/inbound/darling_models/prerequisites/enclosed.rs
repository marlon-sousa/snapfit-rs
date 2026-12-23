//! Adapter: the entries brackets right after `deps` hold, read as those
//! of `deps = [...]`. Plays the role of its parent.

use quote::quote;

use super::{PrerequisiteEntry, PrerequisiteList, entries_of, written};
use crate::adapters::inbound::brackets::{enclosure, entries_to_list, field_entries};
use crate::domain::{ArgumentProblem, Enclosed, EnclosedList, ListEntries};

/// The entries brackets right after `deps` hold, read as those of
/// `deps = [...]` when they read as its entries, with the brackets;
/// brackets holding lists that make no one list, an array's contents, or
/// what reads as no entries, are only refused.
pub(super) fn enclosed(list: &syn::MetaList) -> PrerequisiteList {
    let written = Enclosed {
        enclosure: enclosure(&list.delimiter),
        value: written(&list.tokens),
    };
    match (
        field_entries(&list.tokens),
        listed_entries(entries_to_list(&list.tokens)),
    ) {
        (entries @ ListEntries::Written(_), Some(read)) => {
            PrerequisiteList(read, Some(EnclosedList { written, entries }))
        }
        (ListEntries::Written(_), None) => {
            PrerequisiteList::refused(enclosed_refusal(written, ListEntries::Untaken))
        }
        (entries @ (ListEntries::Nested | ListEntries::Array | ListEntries::Untaken), _) => {
            PrerequisiteList::refused(enclosed_refusal(written, entries))
        }
    }
}

fn enclosed_refusal(written: Enclosed, entries: ListEntries) -> ArgumentProblem {
    ArgumentProblem::DepsEnclosed(Box::new(EnclosedList { written, entries }))
}

/// The entries of `deps = [...]` that `listed` would be between its square
/// brackets, or none when they read as no list.
fn listed_entries(listed: proc_macro2::TokenStream) -> Option<Vec<PrerequisiteEntry>> {
    syn::parse2::<syn::ExprArray>(quote!([#listed]))
        .ok()
        .as_ref()
        .map(entries_of)
}
