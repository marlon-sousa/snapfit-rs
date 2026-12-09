//! Adapter: the `async` keyword of a generated function that is awaited.

use syn::Token;

use crate::domain::Execution;

/// The `async` keyword of an awaited function, with the call-site span,
/// which keeps rustc's `async_fn_in_trait` lint quiet on a factory method
/// (rustc 1.85 and 1.97).
pub(super) fn asyncness(execution: Execution) -> Option<Token![async]> {
    execution.is_async().then(<Token![async]>::default)
}
