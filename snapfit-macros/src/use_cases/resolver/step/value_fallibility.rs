//! Policy: whether building one of a step's values can fail. Plays the role of its parent.

use super::fresh_value::is_fresh_value;
use crate::domain::{Fallibility, Link};

/// A value can fail when its own build can, or when a fresh value of a
/// transient it receives can.
pub(super) fn value_fallibility<F>(own: Fallibility, links: &[Link<F>]) -> Fallibility {
    if own.is_fallible() || links.iter().any(is_fallible_fresh_value) {
        Fallibility::Fallible
    } else {
        Fallibility::Infallible
    }
}

pub(in crate::use_cases::resolver) fn is_fallible_fresh_value<F>(link: &Link<F>) -> bool {
    is_fresh_value(link) && link.step.value_fallibility.is_fallible()
}
