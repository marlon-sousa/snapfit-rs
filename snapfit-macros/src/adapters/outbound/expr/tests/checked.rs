use rstest::rstest;
use syn::parse_quote;

use crate::adapters::outbound::expr::{ErrorTarget, Site, ValueSource, construct};
use crate::adapters::outbound::test_support::{plan_for, step};
use crate::domain::{Execution, FreshValues};
use crate::test_support::compact;

/// `value`, checked to be `ty`, as a function that is no `async fn` checks
/// the value of a field that names its `implementation`.
pub(super) fn assignment_checked(value: &str, ty: &str) -> String {
    format!("{{let__snapfit_unchecked={value};{}}}", assigned(ty))
}

/// The block that checks `__snapfit_unchecked` to be `ty` by a destructuring
/// assignment, which rustc 1.97 and 1.85 suggest no edit for.
fn assigned(ty: &str) -> String {
    format!(
        "{{let__snapfit_checked:{ty};(__snapfit_checked,)=(__snapfit_unchecked,);__snapfit_checked}}"
    )
}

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

/// `value` of a field that names its `implementation`, checked to be `ty` by
/// a destructuring assignment inside a closure called where it is written.
fn closure_checked(value: &str, ty: &str) -> String {
    format!("{{let__snapfit_unchecked={value};(||{})()}}", assigned(ty))
}

#[rstest]
#[case::plain_in_a_sync_fn(
    Execution::Sync,
    "clock",
    "::std::sync::Arc::new(<Clock>::new())".to_owned()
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
    "::std::sync::Arc::new({let__snapfit_unchecked=<Clock>::new();(||->Clock{__snapfit_unchecked})()})"
        .to_owned()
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
fn a_value_is_checked_in_a_closure_in_an_async_fn_by_an_assignment_for_an_implementation_and_elsewhere_only_for_one(
    #[case] body: Execution,
    #[case] field: &str,
    #[case] expected: String,
) {
    assert_eq!(built_in(body, field), expected);
}
