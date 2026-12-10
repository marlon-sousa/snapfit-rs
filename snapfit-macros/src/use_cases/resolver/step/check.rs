//! Policy: how a value a sync call builds in sync code is checked to be the
//! type its call builds. Plays the role of its parent.

use crate::domain::{Binding, Call, Check, Implementation};

#[cfg(test)]
mod tests;

/// How a value built by `call`, which every place binds as `binding` says,
/// of a field naming `implementation`, is checked in sync code: in a closure
/// for a transient whose value is bound everywhere, as in async code, so
/// that a sync place and an async one write the same diagnostic; by a `let`
/// for a field that names its implementation; not at all otherwise.
pub(super) fn sync_check<T>(
    call: &Call,
    binding: Binding,
    implementation: &Implementation<T>,
) -> Check {
    if call.is_factory() {
        Check::Nothing
    } else if binding.is_everything() {
        Check::Closure
    } else if implementation.is_named() {
        Check::Let
    } else {
        Check::Nothing
    }
}
