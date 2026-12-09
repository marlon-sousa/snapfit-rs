//! Steps of the scenarios whose transients take a context: the report
//! desk's borrowed one, the search desk's owned one, and a macro's.

use std::sync::Arc;

use cucumber::{then, when};

use crate::context_containers::reports::{EUROPE, ReportRequest};
use crate::context_world::WrittenContexts;
use crate::world::ContainerWorld;

fn request(customer: &str, month: u8) -> ReportRequest {
    ReportRequest {
        customer: customer.to_string(),
        month,
    }
}

#[when("the report desk is opened")]
fn when_report_desk_opened(world: &mut ContainerWorld) {
    world.built.contexts.open_report_desk();
}

#[when(expr = "the filter is got for the request of customer {string} for month {int}")]
fn when_filter_got(world: &mut ContainerWorld, customer: String, month: u8) {
    world.built.contexts.get_filter(request(&customer, month));
}

#[then(expr = "the filter should keep the rows of customer {string}")]
fn then_filter_keeps(world: &mut ContainerWorld, customer: String) {
    assert_eq!(world.built.contexts.filter().customer, customer);
}

#[then(expr = "the request should still be the caller's own, for month {int}")]
fn then_request_kept(world: &mut ContainerWorld, month: u8) {
    assert_eq!(world.built.contexts.request().month, month);
}

#[then(
    expr = "the filter and the page got with one request of customer {string} for month {int} should both be built from it"
)]
fn then_one_request_two_getters(world: &mut ContainerWorld, customer: String, month: u8) {
    let desk = world.built.contexts.report_desk();
    let request = request(&customer, month);
    let filter = desk.get_filter(&request);
    let page = desk.get_page(&request);
    assert_eq!(filter.customer, customer);
    assert_eq!(page.month, month);
}

#[when(expr = "the report is got for the request of customer {string} for month {int}")]
fn when_report_got(world: &mut ContainerWorld, customer: String, month: u8) {
    world.built.contexts.get_report(request(&customer, month));
}

#[then("the report should be built by its own new from the desk's config")]
fn then_report_built_by_new(world: &mut ContainerWorld) {
    let config = world.built.contexts.report_desk().get_config();
    assert_eq!(
        world.built.contexts.report().title,
        format!("{} report", config.desk_name)
    );
    assert_eq!(
        Arc::strong_count(&config),
        2,
        "the desk and this test hold the config"
    );
}

#[then(
    expr = "its filter should keep the rows of customer {string} and its page should show month {int}"
)]
fn then_report_parts(world: &mut ContainerWorld, customer: String, month: u8) {
    let report = world.built.contexts.report();
    assert_eq!(report.filter.customer, customer);
    assert_eq!(report.page.month, month);
}

#[then("the stamp got for a request should be built by the stamp's own new")]
fn then_stamp_built(world: &mut ContainerWorld) {
    let stamp = world
        .built
        .contexts
        .report_desk()
        .get_stamp(&request("Ada", 1));
    assert_eq!(stamp.text, "approved");
}

#[then(expr = "the tax got for the region {string} should be built for that region")]
fn then_tax_for_region(world: &mut ContainerWorld, region: String) {
    assert_eq!(EUROPE.code, region);
    let tax = world.built.contexts.report_desk().get_tax(&EUROPE);
    assert_eq!(tax.region, region);
}

#[when("the search desk is opened")]
fn when_search_desk_opened(world: &mut ContainerWorld) {
    world.built.contexts.open_search_desk();
}

#[when(expr = "the matcher is got for the query {string}")]
fn when_matcher_got(world: &mut ContainerWorld, query: String) {
    world.built.contexts.get_matcher(&query);
}

#[then(expr = "the matcher should hold the query {string} itself, not a clone")]
fn then_matcher_holds_query(world: &mut ContainerWorld, query: String) {
    let held = &world.built.contexts.matcher().query;
    assert_eq!(held.text, query);
    assert_eq!(held.clones_away, 0, "the matcher holds a clone");
}

#[when(expr = "the search is got for the query {string}")]
fn when_search_got(world: &mut ContainerWorld, query: String) {
    world.built.contexts.get_search(&query);
}

#[then(expr = "its matcher should hold a clone of the query {string}, made from the caller's own")]
fn then_matcher_holds_clone(world: &mut ContainerWorld, query: String) {
    let held = &world.built.contexts.search().matcher.query;
    assert_eq!(held.text, query);
    assert_eq!(
        held.clones_away, 1,
        "the matcher holds the query itself or a clone of a clone"
    );
}

#[then("its ranking should hold the query itself")]
fn then_ranking_holds_query(world: &mut ContainerWorld) {
    assert_eq!(world.built.contexts.search().ranking.query.clones_away, 0);
}

#[when(
    expr = "the desk that a macro_rules! writes with the context type it is passed as \"{written_contexts}\" is opened"
)]
fn when_macro_desk_opened(world: &mut ContainerWorld, written: WrittenContexts) {
    world.built.contexts.summarise_through_macro_desk(written);
}

#[then(
    expr = "its summary should pass the request on to its filter, which keeps the rows of customer {string}"
)]
fn then_macro_summary(world: &mut ContainerWorld, customer: String) {
    assert_eq!(world.built.contexts.macro_filter().customer, customer);
}
