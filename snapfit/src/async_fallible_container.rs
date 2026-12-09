//! Entity: the trait every async container with a fallible singleton implements.

use crate::BuildError;

/// Implemented by every `#[container]` struct with a singleton marked
/// `async = true` and one marked `fallible = true`, in place of
/// [`FallibleContainer`](crate::FallibleContainer).
///
/// The `#[container]` attribute writes the implementation: such a container
/// is built with `try_new().await`, which stops at the first field that
/// fails. As with [`AsyncContainer`](crate::AsyncContainer), its future is
/// not promised to be `Send`.
#[allow(async_fn_in_trait)]
pub trait AsyncFallibleContainer: Sized {
    /// Builds every singleton in dependency order, awaiting those built
    /// asynchronously, or returns the error of the first one that fails,
    /// after dropping the ones already built.
    async fn try_new() -> Result<Self, BuildError>;
}
