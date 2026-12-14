//! Tests: a value a function of the user builds, checked to be its type.

use rstest::rstest;
use syn::parse_quote;

use super::assignment::{assigned, assignment_checked};
use crate::adapters::outbound::expr::{ErrorTarget, Site, ValueSource, construct};
use crate::adapters::outbound::test_support::{plan_for, step};
use crate::domain::{Execution, FreshValues};
use crate::test_support::compact;

/// The code that builds `field` of `App` in a function that is `body`.
fn built_in(body: Execution, field: &str) -> String {
    let plan = plan_for(parse_quote! {
        struct App {
            #[singleton]
            clock: Arc<Clock>,
            #[singleton(implementation = DiskReader)]
            reader: Arc<dyn Reader>,
            #[singleton(build = factory)]
            made: Arc<Made>,
            #[singleton(build = default)]
            defaulted: Settings,
        }
    });
    compact(construct(
        step(&plan, field),
        Site {
            container: plan.syntax,
            source: ValueSource::Locals,
            errors: ErrorTarget::Boxed,
            fresh: FreshValues::OneAfterAnother,
            body,
        },
    ))
}

/// `value`, checked to be `ty` by a destructuring assignment inside a
/// closure called where it is written.
fn closure_checked(value: &str, ty: &str) -> String {
    format!("{{let__snapfit_unchecked={value};(||{})()}}", assigned(ty))
}

#[rstest]
#[case::plain_in_a_sync_fn(
    Execution::Sync,
    "clock",
    format!(
        "::std::sync::Arc::new({})",
        assignment_checked("<Clock>::new()", "Clock")
    )
)]
#[case::implementation_in_a_sync_fn(
    Execution::Sync,
    "reader",
    format!(
        "{{let__snapfit_implementation=::std::sync::Arc::new({});__snapfit_implementation}}",
        assignment_checked("<DiskReader>::new()", "DiskReader")
    )
)]
#[case::plain_in_an_async_fn(
    Execution::Async,
    "clock",
    format!(
        "::std::sync::Arc::new({})",
        closure_checked("<Clock>::new()", "Clock")
    )
)]
#[case::implementation_in_an_async_fn(
    Execution::Async,
    "reader",
    format!(
        "{{let__snapfit_implementation=::std::sync::Arc::new({});__snapfit_implementation}}",
        closure_checked("<DiskReader>::new()", "DiskReader")
    )
)]
#[case::factory_in_an_async_fn(
    Execution::Async,
    "made",
    "<AppasAppFactories>::build_made(AppMadeInputs{})".to_owned()
)]
#[case::default_in_a_sync_fn(
    Execution::Sync,
    "defaulted",
    "<Settingsas::std::default::Default>::default()".to_owned()
)]
fn a_value_a_function_of_the_user_builds_is_checked_by_an_assignment_in_a_closure_in_an_async_fn(
    #[case] body: Execution,
    #[case] field: &str,
    #[case] expected: String,
) {
    assert_eq!(built_in(body, field), expected);
}
