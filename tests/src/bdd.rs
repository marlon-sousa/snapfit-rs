#![deny(warnings)]

mod async_build_containers;
mod async_build_world;
mod async_containers;
mod async_transient_containers;
mod async_transient_world;
mod async_world;
mod build_containers;
mod build_world;
mod builder_containers;
mod codegen_containers;
mod concurrent_containers;
mod concurrent_world;
mod containers;
mod context_containers;
mod context_world;
mod defaults_containers;
mod defaults_world;
mod dispatch_world;
mod dispatched_containers;
mod dispatched_traits;
mod factory_containers;
mod fallible_containers;
mod fallible_transient_containers;
mod fallible_transient_world;
mod fallible_world;
mod fixture_outcomes;
mod layered_containers;
mod provider_containers;
mod provider_world;
mod services;
mod stale_library;
mod steps;
mod swap_containers;
mod swap_world;
mod tasks;
mod transient_containers;
mod transient_world;
mod typed_error_containers;
mod typed_error_world;
mod world;

use std::path::Path;
use std::thread;

use cucumber::World as _;
use futures::executor::block_on;
use world::ContainerWorld;

/// The stack Linux gives a program's main thread. Windows gives it 1 MiB,
/// which cucumber 0.21.1 nearly fills in a debug build.
const RUNNER_STACK: usize = 8 * 1024 * 1024;

fn main() {
    thread::Builder::new()
        .stack_size(RUNNER_STACK)
        .spawn(run_features)
        .expect("the runner's thread starts")
        .join()
        .expect("every scenario passes");
}

fn run_features() {
    // The build with the `unstable` feature, which enables nothing from
    // 0.5.0, runs the same suite.
    let feature_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("features/stable");

    block_on(
        ContainerWorld::cucumber()
            .fail_on_skipped()
            .run_and_exit(feature_path),
    );
}
