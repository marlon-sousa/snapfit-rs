//! Policy: whether building one of a step's values is awaited. Plays the role of its parent.

use super::fresh_value::is_fresh_value;
use crate::domain::{Execution, Link};

/// A value is awaited when its own build is, or when a fresh value of a
/// transient it receives is.
pub(super) fn value_execution<F>(own: Execution, links: &[Link<F>]) -> Execution {
    if own.is_async() || links.iter().any(is_async_fresh_value) {
        Execution::Async
    } else {
        Execution::Sync
    }
}

fn is_async_fresh_value<F>(link: &Link<F>) -> bool {
    is_fresh_value(link) && link.step.value_execution.is_async()
}
