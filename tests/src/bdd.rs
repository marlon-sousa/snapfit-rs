#![deny(warnings)]

mod build_containers;
mod build_world;
mod builder_containers;
mod codegen_containers;
mod containers;
mod context_containers;
mod context_world;
mod dispatch_world;
mod dispatched_containers;
mod dispatched_traits;
mod factory_containers;
mod fallible_containers;
mod fallible_transient_containers;
mod fallible_transient_world;
mod fallible_world;
mod fixture_outcomes;
mod provider_containers;
mod provider_world;
mod services;
mod stale_library;
mod steps;
mod swap_containers;
mod swap_world;
mod transient_containers;
mod transient_world;
mod typed_error_containers;
mod typed_error_world;
#[cfg(feature = "unstable")]
mod unstable_build_containers;
#[cfg(feature = "unstable")]
mod unstable_containers;
#[cfg(feature = "unstable")]
mod unstable_world;
mod world;

use std::path::Path;

use cucumber::World as _;
use futures::executor::block_on;
use world::ContainerWorld;

/// The stable suite runs without the `unstable` feature so it can prove the
/// gate; the unstable suite is a separate build (`cargo xtask test` runs both).
const SUITE: &str = if cfg!(feature = "unstable") {
    "features/unstable"
} else {
    "features/stable"
};

fn main() {
    let feature_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SUITE);

    block_on(
        ContainerWorld::cucumber()
            .fail_on_skipped()
            .run_and_exit(feature_path),
    );
}
