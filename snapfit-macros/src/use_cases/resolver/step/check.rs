//! Policy: how a value is checked to be the type its call builds, in sync
//! code and in async code, where the call may be awaited. Plays the role of
//! its parent.

use crate::domain::{Binding, Call, Check, Execution, Implementation, TypeSpelling};

#[cfg(test)]
mod tests;

/// How a value built by `call`, which every place binds as `binding` says,
/// of a field that names `implementation`, is checked in sync code: in a
/// closure, as in async code, so that a sync place and an async one write
/// the same diagnostic, for a transient no factory builds whose value is
/// bound everywhere, or that names its implementation, even when its own
/// type holds a type macro or an `impl Trait`, by an assignment inside it
/// when it names its implementation; by an assignment for a singleton that
/// names its implementation; not at all otherwise.
pub(super) fn sync_check<T>(
    call: &Call,
    binding: Binding,
    implementation: &Implementation<T>,
) -> Check {
    match binding {
        _ if call.is_factory() => Check::Nothing,
        Binding::Everything | Binding::ReceivedAndAwaited if implementation.is_named() => {
            Check::AssignedInClosure
        }
        Binding::Everything => Check::Closure,
        Binding::Nothing if implementation.is_named() => Check::Assigned,
        Binding::Nothing | Binding::Received | Binding::ReceivedAndAwaited => Check::Nothing,
    }
}

/// How a value built by `call`, which is `execution`, of a field written as
/// `spelling` that names `implementation`, is checked in async code: in a
/// closure, so that rustc 1.97 suggests no `.await` inside the user's
/// tokens, by an assignment inside it when the field names its
/// implementation, unless a factory's trait types it, or the field names no
/// implementation and either holds an `impl Trait`, which no closure may
/// return, or is awaited, when its type pins what the call awaits.
pub(super) fn async_check<T>(
    call: &Call,
    execution: Execution,
    spelling: TypeSpelling,
    implementation: &Implementation<T>,
) -> Check {
    let own_type_unchecked = spelling.is_unnameable() || execution.is_async();
    if call.is_factory() || (own_type_unchecked && !implementation.is_named()) {
        Check::Nothing
    } else if implementation.is_named() {
        Check::AssignedInClosure
    } else {
        Check::Closure
    }
}
