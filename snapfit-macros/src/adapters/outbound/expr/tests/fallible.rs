//! Tests: the value of a field marked `fallible = true`, wrapped into a
//! `BuildError` or held by its variant of the getter's error enum.

use rstest::rstest;
use syn::parse_quote;

use super::super::{ErrorTarget, Site, construct};
use super::expected::assignment_checked;
use super::{ValueSource, built, wrapped};
use crate::adapters::outbound::test_support::{plan_for, step};
use crate::domain::{Execution, FreshValues};
use crate::test_support::compact;

#[rstest]
#[case::arc_by_new(
    "db",
    format!(
        "::std::sync::Arc::new({})",
        assignment_checked(
            &wrapped(
                "<Database>::new(<Configas::std::clone::Clone>::clone(&__snapfit_config))",
                "db"
            ),
            "Database"
        )
    )
)]
#[case::builder(
    "cache",
    assignment_checked(
        &wrapped(
            "(<Cache>::builder()).config(<Configas::std::clone::Clone>::clone(&__snapfit_config)).build()",
            "cache",
        ),
        "Cache"
    )
)]
#[case::factory(
    "gateway",
    wrapped(
        "<r#AppasAppFactories>::build_gateway(AppGatewayInputs{config:<Configas::std::clone::Clone>::clone(&__snapfit_config)})",
        "gateway",
    )
)]
fn every_way_of_building_a_fallible_field_is_wrapped_with_the_names_rust_reads(
    #[case] field: &str,
    #[case] expected: String,
) {
    let item: syn::ItemStruct = parse_quote! {
        struct r#App {
            #[singleton]
            config: Config,
            #[singleton(deps = [config], fallible = true)]
            r#db: Arc<Database>,
            #[singleton(deps = [config], fallible = true, build = builder)]
            cache: Cache,
            #[singleton(deps = [config], fallible = true, build = factory)]
            gateway: Arc<dyn Gateway>,
        }
    };
    assert_eq!(built(item, field, ValueSource::Locals), expected);
}

/// What builds `session` of `App` and checks it returns the error it names.
const PINNED: &str = "let__snapfit_built=<Session>::new();let__snapfit_built:::std::result::Result<_,OpenFailed>=::snapfit::__private::TypedBuildResult::into_result(__snapfit_built);";

#[rstest]
#[case::boxed(
    None,
    format!("match{{{PINNED}::snapfit::__private::BuildResult::into_build_result(__snapfit_built,\"App\",\"session\")}}"),
    "Err(::std::convert::From::from(__snapfit_error))"
)]
#[case::typed(
    Some(quote::format_ident!("AppSessionError")),
    format!("match{{{PINNED}__snapfit_built}}"),
    "Err(AppSessionError::Session(__snapfit_error))"
)]
fn a_field_naming_its_error_is_checked_to_return_it_then_boxed_or_held_by_its_variant(
    #[case] error_enum: Option<syn::Ident>,
    #[case] taken: String,
    #[case] failure: &str,
) {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient(fallible = true, error = OpenFailed)]
            session: Session,
        }
    });
    let code = compact(construct(
        step(&plan, "session"),
        Site {
            container: plan.syntax,
            source: ValueSource::ContainerFields,
            errors: error_enum
                .as_ref()
                .map_or(ErrorTarget::Boxed, ErrorTarget::Typed),
            fresh: FreshValues::OneAfterAnother,
            body: Execution::Sync,
        },
    ));

    assert_eq!(
        code,
        format!(
            "{{let__snapfit_transient:Session={{let__snapfit_unchecked={taken}{{::std::result::Result::Ok(__snapfit_value)=>__snapfit_value,::std::result::Result::Err(__snapfit_error)=>{{return::std::result::Result::{failure}}}}};(||{{let__snapfit_checked:Session;(__snapfit_checked,)=(__snapfit_unchecked,);__snapfit_checked}})()}};__snapfit_transient}}"
        )
    );
}
