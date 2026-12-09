//! Entity: the trait every async container whose singletons cannot fail implements.

/// Implemented by every `#[container]` struct with a singleton marked
/// `async = true` and none marked `fallible = true`, in place of
/// [`Container`](crate::Container).
///
/// The `#[container]` attribute writes the implementation: such a container
/// is built with `new().await`, and each of its singletons is then read with
/// its generated getter, which stays synchronous.
///
/// The future `new()` returns is not promised to be `Send`: it is `Send`
/// when every singleton's build is and every singleton is, which rustc
/// checks wherever the code names the container.
#[allow(async_fn_in_trait)]
pub trait AsyncContainer: Sized {
    /// Builds every singleton in dependency order, awaiting those built
    /// asynchronously.
    async fn new() -> Self;
}
