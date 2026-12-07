//! Policy: how each prerequisite reaches its dependent. Plays the role of its parent.

use std::rc::Rc;

use crate::domain::{Delivery, Lifecycle, Link, Step};

/// A singleton receives a provider of each transient it lists; everything
/// else receives a value.
pub(super) fn link_to<F>(dependent: Lifecycle, prerequisite: Rc<Step<F>>) -> Link<F> {
    let delivery = match (dependent, prerequisite.lifecycle) {
        (Lifecycle::Singleton, Lifecycle::Transient) => Delivery::Provider,
        (Lifecycle::Singleton | Lifecycle::Transient, Lifecycle::Singleton)
        | (Lifecycle::Transient, Lifecycle::Transient) => Delivery::Value,
    };
    Link::new(prerequisite, delivery)
}
