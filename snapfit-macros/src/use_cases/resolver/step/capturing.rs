//! Policy: which borrows the `impl Trait` of a transient's type captures.
//! Plays the role of its parent.

use crate::domain::{Borrowing, Call, Capturing, TypeSpelling};

#[cfg(test)]
mod tests;

/// Every borrow, when a factory given a borrowed context returns a type
/// written as `spelling` that holds an `impl Trait`, whose value may keep it.
pub(super) fn capturing(
    call: &Call,
    context: Option<Borrowing>,
    spelling: TypeSpelling,
) -> Capturing {
    let borrows = context.is_some_and(|borrowing| borrowing.is_shared());
    if call.is_factory() && borrows && spelling.is_unnameable() {
        Capturing::EveryBorrow
    } else {
        Capturing::ByEdition
    }
}
