//! Tests: a dispatched field, its implementation checked, then wrapped in
//! its variant.

use rstest::rstest;
use syn::parse_quote;

use super::assignment::assignment_checked;
use super::{built, wrapped};
use crate::adapters::outbound::expr::ValueSource;

#[rstest]
#[case::plain("plain", assignment_checked("<MySql>::new()", "MySql"))]
#[case::connected(
    "connected",
    assignment_checked(
        "<Postgres>::connect(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config))",
        "Postgres"
    )
)]
#[case::defaulted(
    "defaulted",
    "<Memoryas::std::default::Default>::default()".to_owned()
)]
#[case::built(
    "built",
    assignment_checked(
        "(<Cache<Order>>::builder()).config(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config)).build()",
        "Cache<Order>"
    )
)]
fn a_dispatched_field_checks_the_implementation_a_function_of_the_user_builds_then_wraps_it_in_its_variant_then_in_its_arc(
    #[case] field: &str,
    #[case] value: String,
) {
    let item: syn::ItemStruct = parse_quote! {
        #[static_dispatch_for(Database as Db)]
        struct App {
            #[singleton]
            config: Arc<Config>,
            #[singleton(implementation = MySql)]
            plain: Arc<Db>,
            #[singleton(deps = [config], implementation = Postgres, build = constructor(connect))]
            connected: std::sync::Arc<Db>,
            #[singleton(implementation = Memory, build = default)]
            defaulted: Arc<Db>,
            #[singleton(deps = [config], implementation = Cache<Order>, build = builder)]
            built: Arc<Db>,
        }
    };
    assert_eq!(
        built(item, field, ValueSource::Locals),
        format!("::std::sync::Arc::new(<Db>::of({value}))")
    );
}

#[test]
fn a_fallible_dispatched_field_unwraps_and_checks_the_implementation_before_wrapping_it() {
    let item: syn::ItemStruct = parse_quote! {
        #[static_dispatch_for(Database as Db)]
        struct App {
            #[singleton(implementation = MySql, fallible = true)]
            db: Arc<Db>,
        }
    };

    assert_eq!(
        built(item, "db", ValueSource::Locals),
        format!(
            "::std::sync::Arc::new(<Db>::of({}))",
            assignment_checked(&wrapped("<MySql>::new()", "db"), "MySql")
        )
    );
}
