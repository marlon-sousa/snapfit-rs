//! Policy: how a value a call builds is checked to be the type its call
//! builds, in sync code and in async code. Plays the role of its parent.

use crate::domain::{Binding, Call, Check, Implementation, TypeSpelling};

#[cfg(test)]
mod tests;

/// How a value built by `call`, which every place binds as `binding` says,
/// of a field whose type is written as `spelling` and that names
/// `implementation`, is checked in sync code: by an assignment for a
/// singleton a factory does not build, and for any other value as in async
/// code, so that a sync place and an async one write the same diagnostic.
pub(super) fn sync_check<T>(
    call: &Call,
    binding: Binding,
    spelling: TypeSpelling,
    implementation: &Implementation<T>,
) -> Check {
    match binding {
        Binding::Nothing if !call.is_factory() => Check::Assigned,
        _ => async_check(call, spelling, implementation),
    }
}

/// How a value built by `call`, of a field whose type is written as
/// `spelling` and that names `implementation`, is checked in async code: by
/// an assignment inside a closure, so that rustc 1.97 suggests no `.await`
/// inside the user's tokens, unless a factory builds it, whose trait types
/// it, or the assignment would name the field's own type and that type holds
/// an `impl Trait`, which no `let` may name.
pub(super) fn async_check<T>(
    call: &Call,
    spelling: TypeSpelling,
    implementation: &Implementation<T>,
) -> Check {
    if call.is_factory() || (spelling.is_unnameable() && !implementation.is_named()) {
        Check::Nothing
    } else {
        Check::AssignedInClosure
    }
}
