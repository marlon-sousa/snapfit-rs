use rstest::rstest;
use syn::parse_quote;

use super::assignment::assignment_checked;
use super::{built, wrapped};
use crate::adapters::outbound::expr::ValueSource;

#[rstest]
#[case::plain("plain", "<MySql>::new()", "MySql")]
#[case::connected(
    "connected",
    "<Postgres>::connect(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config))",
    "Postgres"
)]
#[case::defaulted("defaulted", "<Memoryas::std::default::Default>::default()", "Memory")]
#[case::built(
    "built",
    "(<Cache<Order>>::builder()).config(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config)).build()",
    "Cache<Order>"
)]
fn a_dispatched_field_checks_the_implementation_it_names_then_wraps_it_in_its_variant_then_in_its_arc(
    #[case] field: &str,
    #[case] call: &str,
    #[case] implementation: &str,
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
        format!(
            "::std::sync::Arc::new(<Db>::of({}))",
            assignment_checked(call, implementation)
        )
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
