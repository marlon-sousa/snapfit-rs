use rstest::rstest;
use syn::parse_quote;

use super::built;
use crate::adapters::outbound::expr::ValueSource;

#[rstest]
#[case::plain("plain", "::std::sync::Arc::new(<Db>::of(<MySql>::new()))")]
#[case::connected(
    "connected",
    "::std::sync::Arc::new(<Db>::of(<Postgres>::connect(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config))))"
)]
#[case::defaulted(
    "defaulted",
    "::std::sync::Arc::new(<Db>::of(<Memoryas::std::default::Default>::default()))"
)]
#[case::built(
    "built",
    "::std::sync::Arc::new(<Db>::of((<Cache<Order>>::builder()).config(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config)).build()))"
)]
fn a_dispatched_field_wraps_the_implementation_it_names_in_its_variant_then_in_its_arc(
    #[case] field: &str,
    #[case] expected: &str,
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
    assert_eq!(built(item, field, ValueSource::Locals), expected);
}

#[test]
fn a_fallible_dispatched_field_unwraps_the_implementation_before_wrapping_it() {
    let item: syn::ItemStruct = parse_quote! {
        #[static_dispatch_for(Database as Db)]
        struct App {
            #[singleton(implementation = MySql, fallible = true)]
            db: Arc<Db>,
        }
    };

    assert_eq!(
        built(item, "db", ValueSource::Locals),
        "::std::sync::Arc::new(<Db>::of(match{let__snapfit_built=<MySql>::new();::snapfit::__private::BuildResult::into_build_result(__snapfit_built,\"App\",\"db\")}{::std::result::Result::Ok(__snapfit_value)=>__snapfit_value,::std::result::Result::Err(__snapfit_error)=>{return::std::result::Result::Err(::std::convert::From::from(__snapfit_error))}}))"
    );
}
