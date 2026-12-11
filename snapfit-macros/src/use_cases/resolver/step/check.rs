//! Policy: how a value a sync call builds is checked to be the type its call
//! builds, in sync code and in async code. Plays the role of its parent.

use crate::domain::{Binding, Call, Check, Implementation, TypeSpelling};

#[cfg(test)]
mod tests;

/// How a value built by `call`, which every place binds as `binding` says,
/// of a field whose type is written as `spelling` and that names
/// `implementation`, is checked in sync code: in a closure, as in async
/// code, so that a sync place and an async one write the same diagnostic,
/// for a transient whose value is bound everywhere, or whose type holds an
/// `impl Trait` and that names its implementation, the type the closure
/// then returns; by a `let` for any other field that names its
/// implementation; not at all otherwise.
pub(super) fn sync_check<T>(
    call: &Call,
    binding: Binding,
    spelling: TypeSpelling,
    implementation: &Implementation<T>,
) -> Check {
    if call.is_factory() {
        Check::Nothing
    } else if binding.is_everything() || (spelling.is_unnameable() && implementation.is_named()) {
        Check::Closure
    } else if implementation.is_named() {
        Check::Let
    } else {
        Check::Nothing
    }
}

/// How a value built by `call`, of a field whose type is written as
/// `spelling` and that names `implementation`, is checked in async code: in
/// a closure, so that rustc suggests no `.await` inside the user's tokens,
/// unless a factory builds it, whose trait types it, or the closure would
/// return the field's own type and that type holds an `impl Trait`, which
/// no closure may return.
pub(super) fn async_check<T>(
    call: &Call,
    spelling: TypeSpelling,
    implementation: &Implementation<T>,
) -> Check {
    if call.is_factory() || (spelling.is_unnameable() && !implementation.is_named()) {
        Check::Nothing
    } else {
        Check::Closure
    }
}
