//! Policy: which prerequisites a step receives as fresh values, whose own
//! failure and awaiting become its own. Plays the role of its parent.

use crate::domain::{Delivery, Link};

/// A transient passed a context is built afresh for the dependent, like one
/// it receives as a value; a provider is not part of the dependent's chain.
pub(super) fn is_fresh_value<F>(link: &Link<F>) -> bool {
    let delivered_built = match link.delivery {
        Delivery::Value | Delivery::WithContext(_) => true,
        Delivery::Provider => false,
    };
    delivered_built && link.step.lifecycle.is_transient()
}
