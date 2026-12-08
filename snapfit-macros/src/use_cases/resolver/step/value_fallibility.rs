//! Policy: whether building one of a step's values can fail. Plays the role of its parent.

use crate::domain::{Delivery, Fallibility, Link};

/// A value can fail when its own build can, or when a fresh value of a
/// transient it receives can.
pub(super) fn value_fallibility<F>(own: Fallibility, links: &[Link<F>]) -> Fallibility {
    if own.is_fallible() || links.iter().any(is_fallible_fresh_value) {
        Fallibility::Fallible
    } else {
        Fallibility::Infallible
    }
}

/// A transient passed a context is built afresh for the dependent, like one
/// it receives as a value.
pub(in crate::use_cases::resolver) fn is_fallible_fresh_value<F>(link: &Link<F>) -> bool {
    let fresh = match link.delivery {
        Delivery::Value | Delivery::WithContext(_) => link.step.lifecycle.is_transient(),
        Delivery::Provider => false,
    };
    fresh && link.step.value_fallibility.is_fallible()
}
