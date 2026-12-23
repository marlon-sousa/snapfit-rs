use std::error::Error;

use cucumber::{then, when};

use crate::concurrent_containers::by_value::PAGE;
use crate::world::ContainerWorld;

#[when("the warehouse, 30 pallets that each rest on the one below, is built by a task")]
fn when_warehouse_built(world: &mut ContainerWorld) {
    world.built.concurrent.build_warehouse();
}

#[then("its top pallet should be 30 pallets high")]
fn then_warehouse_top_is_high(world: &mut ContainerWorld) {
    assert_eq!(world.built.concurrent.top_height(), Some(30));
}

#[when("the kiosks, whose two tills each need its price list, are built concurrently")]
fn when_kiosks_built(world: &mut ContainerWorld) {
    world.built.concurrent.build_kiosks();
}

#[then("the price list should have been cloned twice, once for each till")]
fn then_price_list_cloned_for_each_till(world: &mut ContainerWorld) {
    assert_eq!(world.built.concurrent.price_clones(), Some(2));
}

#[when("the cafe whose grinder fails while its boiler is still heating is built")]
fn when_cafe_built(world: &mut ContainerWorld) {
    world.built.concurrent.build_cafe();
}

#[then("try_new should return the grinder's failure")]
fn then_cafe_returns_grinder_failure(world: &mut ContainerWorld) {
    assert_eq!(
        world
            .built
            .concurrent
            .failure()
            .source()
            .map(ToString::to_string)
            .as_deref(),
        Some("the grinder is jammed")
    );
}

#[then("the boiler should finish heating and be dropped, and the barista should never start")]
fn then_boiler_finishes_whole(world: &mut ContainerWorld) {
    assert_eq!(
        world.built.concurrent.events(),
        [
            "boiler started",
            "grinder failed",
            "boiler finished",
            "boiler dropped",
        ]
    );
}

#[when("the cafe whose grinder panics while its boiler is still heating is built")]
fn when_broken_cafe_built(world: &mut ContainerWorld) {
    world.built.concurrent.build_broken_cafe();
}

#[then("the caller of new should meet the grinder's own panic")]
fn then_caller_meets_the_panic(world: &mut ContainerWorld) {
    assert_eq!(world.built.concurrent.panic(), Some("the grinder exploded"));
}

#[when("the future of new is dropped while the boiler of a cafe is still heating")]
fn when_cafe_build_dropped(world: &mut ContainerWorld) {
    world.built.concurrent.start_and_drop_broken_cafe();
}

#[then("the boiler should stop heating, and the barista should never start")]
fn then_boiler_stops(world: &mut ContainerWorld) {
    assert_eq!(
        world.built.concurrent.events(),
        ["boiler started", "boiler interrupted"]
    );
}

#[when("the library, whose two catalogues each load a large page, starts to be built")]
fn when_library_measured(world: &mut ContainerWorld) {
    world.built.concurrent.measure_library();
}

#[then("the future of its new should be smaller than one page")]
fn then_library_future_is_small(world: &mut ContainerWorld) {
    assert!(
        world
            .built
            .concurrent
            .future_size()
            .is_some_and(|size| size < PAGE)
    );
}
