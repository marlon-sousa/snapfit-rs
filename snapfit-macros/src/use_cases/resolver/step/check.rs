//! Policy: how a value a call builds is checked to be the type its call
//! builds, in sync code and in async code. Plays the role of its parent.

use crate::domain::{
    Binding, Call, Check, CheckedType, Constructor, Implementation, Lifecycle, TypeSpelling,
};

#[cfg(test)]
mod tests;

/// How a value built by `call`, which every place binds as `binding` says,
/// of a field whose type is written as `spelling` and that names
/// `implementation`, is checked in sync code: by an assignment for a
/// singleton whose call does not type it already, and for any other value as
/// in async code, so that a sync place and an async one write the same diagnostic.
pub(super) fn sync_check<T>(
    call: &Call,
    binding: Binding,
    spelling: TypeSpelling,
    implementation: &Implementation<T>,
) -> Check {
    match binding {
        Binding::Nothing if !typed_by_its_call(call) => Check::Assigned,
        _ => async_check(call, spelling, implementation),
    }
}

/// How a value built by `call`, of a field whose type is written as
/// `spelling` and that names `implementation`, is checked in async code: by
/// an assignment inside a closure, so that rustc 1.97 suggests no `.await`
/// inside the user's tokens, unless its call types it already, or the
/// assignment would name the field's own type and that type holds an
/// `impl Trait`, which no `let` may name.
pub(super) fn async_check<T>(
    call: &Call,
    spelling: TypeSpelling,
    implementation: &Implementation<T>,
) -> Check {
    if typed_by_its_call(call) || (spelling.is_unnameable() && !implementation.is_named()) {
        Check::Nothing
    } else {
        Check::AssignedInClosure
    }
}

/// How a check of a value of `lifecycle`, checked as `check` says, names
/// the type its call builds, written as `spelling`: through the container's
/// hidden function for a transient whose type holds a type macro, which
/// every place that builds it would expand again (SPEC.md, §4.A), checked
/// inside a closure, from which the value of that function is returned,
/// and as written otherwise. A transient's check is the same in sync code
/// and in async code.
pub(super) fn checked_type(
    lifecycle: Lifecycle,
    spelling: TypeSpelling,
    check: Check,
) -> CheckedType {
    match (lifecycle, spelling, check) {
        (Lifecycle::Transient, TypeSpelling::ThroughMacro, Check::AssignedInClosure) => {
            CheckedType::ThroughHiddenFunction
        }
        _ => CheckedType::Written,
    }
}

/// Whether `call` already builds the type it should, so that its value needs
/// no check: a factory's, which its trait types, or `Default::default()`.
fn typed_by_its_call(call: &Call) -> bool {
    matches!(
        call,
        Call::Factory
            | Call::Constructor {
                constructor: Constructor::Default,
                ..
            }
    )
}
