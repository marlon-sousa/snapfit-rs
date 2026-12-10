//! Adapter: darling's refusal of an attribute's settings, as one problem
//! for each setting it refuses. Plays the role of its parent.

use super::{Place, Placed, unreadable};
use crate::domain::ArgumentProblem;

/// darling's refusal as one problem for each thing it refuses, at the
/// attribute. darling's `flatten` never gives an empty list (darling_core
/// 0.21.3's `Error::multiple` panics on an empty list).
pub(super) fn darling_refusals(
    err: darling::Error,
) -> (Placed<ArgumentProblem>, Vec<Placed<ArgumentProblem>>) {
    let whole = err.flatten();
    let mut parts = whole.clone().into_iter().map(at_the_attribute_refusal);
    match parts.next() {
        Some(first) => (first, parts.collect()),
        None => (at_the_attribute_refusal(whole), Vec::new()),
    }
}

fn at_the_attribute_refusal(err: darling::Error) -> Placed<ArgumentProblem> {
    Placed::new(Place::Attribute, unreadable(err))
}

#[cfg(test)]
mod tests;
