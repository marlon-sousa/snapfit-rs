//! Tests: the value of a field marked `fallible = true`, wrapped into a
//! `BuildError` or held by its variant of the getter's error enum.

use syn::parse_quote;

use super::super::{ErrorTarget, Site, construct};
use super::{ValueSource, built};
use crate::adapters::outbound::test_support::{plan_for, step};
use crate::test_support::compact;

#[test]
fn every_way_of_building_a_fallible_field_is_wrapped_with_the_names_rust_reads() {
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
    let wrapped = |built: &str, field: &str| {
        format!(
            "match{{let__snapfit_built={built};::snapfit::__private::BuildResult::into_build_result(__snapfit_built,\"App\",\"{field}\")}}{{::std::result::Result::Ok(__snapfit_value)=>__snapfit_value,::std::result::Result::Err(__snapfit_error)=>{{return::std::result::Result::Err(::std::convert::From::from(__snapfit_error))}}}}"
        )
    };

    let cases = [
        (
            "db",
            format!(
                "::std::sync::Arc::new({})",
                wrapped(
                    "<Database>::new(<Configas::std::clone::Clone>::clone(&__snapfit_config))",
                    "db"
                )
            ),
        ),
        (
            "cache",
            wrapped(
                "(<Cache>::builder()).config(<Configas::std::clone::Clone>::clone(&__snapfit_config)).build()",
                "cache",
            ),
        ),
        (
            "gateway",
            wrapped(
                "<r#AppasAppFactories>::build_gateway(AppGatewayInputs{config:<Configas::std::clone::Clone>::clone(&__snapfit_config)})",
                "gateway",
            ),
        ),
    ];

    for (field, expected) in cases {
        assert_eq!(
            built(item.clone(), field, ValueSource::Locals),
            expected,
            "{field}"
        );
    }
}

#[test]
fn a_field_naming_its_error_is_checked_to_return_it_then_boxed_or_held_by_its_variant() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient(fallible = true, error = OpenFailed)]
            session: Session,
        }
    });
    let error_enum = quote::format_ident!("AppSessionError");
    let pinned = "let__snapfit_built=<Session>::new();let__snapfit_built:::std::result::Result<_,OpenFailed>=::snapfit::__private::TypedBuildResult::into_result(__snapfit_built);";
    let cases = [
        (
            ErrorTarget::Boxed,
            format!(
                "match{{{pinned}::snapfit::__private::BuildResult::into_build_result(__snapfit_built,\"App\",\"session\")}}"
            ),
            "Err(::std::convert::From::from(__snapfit_error))",
        ),
        (
            ErrorTarget::Typed(&error_enum),
            format!("match{{{pinned}__snapfit_built}}"),
            "Err(AppSessionError::Session(__snapfit_error))",
        ),
    ];

    for (errors, taken, failure) in cases {
        let code = compact(construct(
            step(&plan, "session"),
            Site {
                container: plan.syntax,
                source: ValueSource::SelfFields,
                errors,
            },
        ));

        assert!(code.starts_with(&taken), "{code}");
        assert!(code.contains(failure), "{code}");
    }
}
