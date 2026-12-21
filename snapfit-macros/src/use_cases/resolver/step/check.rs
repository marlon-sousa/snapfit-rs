//! Policy: how a value a call builds is checked to be the type its call
//! builds, in sync code and in async code. Plays the role of its parent.

use crate::domain::{Binding, Call, Check, Constructor, TypeSpelling};

#[cfg(test)]
mod tests;

/// How the type a field's call builds is written: as the type its
/// `implementation` names, written as `implementation`, when it names one,
/// and else as its own, written as `spelling`.
pub(super) fn built_spelling(
    spelling: TypeSpelling,
    implementation: Option<TypeSpelling>,
) -> TypeSpelling {
    implementation.unwrap_or(spelling)
}

/// How a value built by `call`, which every place binds as `binding` says,
/// whose call builds a type written as `built`, is checked in sync code: by
/// an assignment for a singleton whose call does not type it already, and
/// for any other value as in async code, so that a sync place and an async
/// one write the same diagnostic.
pub(super) fn sync_check(call: &Call, binding: Binding, built: TypeSpelling) -> Check {
    match binding {
        Binding::Nothing if !typed_by_its_call(call) => Check::Assigned,
        _ => async_check(call, binding, built),
    }
}

/// How a value built by `call`, which every place binds as `binding` says,
/// whose call builds a type written as `built`, is checked in async code:
/// by an assignment inside a closure, so that rustc 1.97 suggests no
/// `.await` inside the user's tokens, to a local typed through the
/// container's hidden function when the value is a transient's and that
/// type holds a type macro, which every place that builds the transient
/// would expand again (SPEC.md, §4.A), while a singleton is built at one
/// place; not at all when its call types it already, or when the type holds
/// an `impl Trait`, which no `let` may name.
pub(super) fn async_check(call: &Call, binding: Binding, built: TypeSpelling) -> Check {
    if typed_by_its_call(call) {
        return Check::Nothing;
    }
    match (built, binding) {
        (TypeSpelling::Written, _) | (TypeSpelling::ThroughMacro, Binding::Nothing) => {
            Check::AssignedInClosure
        }
        (TypeSpelling::ThroughMacro, _) => Check::AssignedThroughHiddenFunction,
        (TypeSpelling::Unnameable, _) => Check::Nothing,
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
