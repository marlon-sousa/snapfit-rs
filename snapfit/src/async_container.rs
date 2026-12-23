//! Entity: the trait every async container whose singletons cannot fail implements.

/// Implemented by every `#[container]` struct with a singleton that is async
/// and none that is fallible, by its own setting or by the container's
/// `field_defaults`, in place of
/// [`Container`](crate::Container).
///
/// The `#[container]` attribute writes the implementation: such a container
/// is built with `new().await`, and each of its singletons is then read with
/// its generated getter, which stays synchronous.
///
/// The future `new()` returns is not promised to be `Send`: it is `Send`
/// when every singleton's build is and every singleton is, and, under
/// `concurrent_build = true`, every singleton another singleton needs,
/// itself or through a transient's provider, is also `Sync`. rustc checks
/// this wherever the code names the container.
#[allow(async_fn_in_trait)]
pub trait AsyncContainer: Sized {
    /// Builds every singleton in dependency order, awaiting those built
    /// asynchronously.
    async fn new() -> Self;
}
