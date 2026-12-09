use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::pretty;

mod context;

/// The transient also has a getter of its provider, and the getter of
/// `r#type` is named and documented without `r#`.
#[test]
fn a_documented_getter_clones_a_singleton_and_builds_a_transient_fresh() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[singleton]
            config: std::sync::Arc<Config>,
            #[transient(deps = [config])]
            cart: Cart,
            #[singleton]
            r#type: Kind,
        }
    });

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

#[test]
fn only_the_getter_of_a_dispatched_field_allows_a_more_private_implementation() {
    let plan = plan_for(parse_quote! {
        #[static_dispatch_for(Database as Db)]
        pub struct App {
            #[singleton(implementation = MySql)]
            db: Arc<Db>,
            #[singleton(implementation = MySql)]
            dynamic: Arc<dyn Database>,
        }
    });

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

#[test]
fn a_transient_whose_value_can_fail_has_a_documented_try_get_returning_the_build_error() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[singleton]
            vault: Arc<Vault>,
            #[transient(deps = [vault], fallible = true)]
            session: Session,
            #[transient(deps = [session])]
            report: Report,
            #[transient(deps = [vault])]
            receipt: Receipt,
        }
    });

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

#[test]
fn a_transient_has_a_documented_getter_of_its_provider_and_a_singleton_has_none() {
    let plan = plan_for(parse_quote! {
        struct Shop {
            #[singleton]
            config: std::sync::Arc<Config>,
            #[transient(deps = [config])]
            r#cart: Cart,
        }
    });

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

#[test]
fn a_transient_whose_chain_names_every_error_has_a_try_get_returning_its_own_enum() {
    let plan = plan_for(parse_quote! {
        pub struct App {
            #[singleton]
            vault: Arc<Vault>,
            #[transient(deps = [vault], fallible = true, error = OpenFailed)]
            session: Session,
            #[transient(deps = [session])]
            report: Report,
            #[transient(deps = [vault], fallible = true)]
            monitor: Monitor,
            #[transient(deps = [session, monitor])]
            dashboard: Dashboard,
        }
    });

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}
