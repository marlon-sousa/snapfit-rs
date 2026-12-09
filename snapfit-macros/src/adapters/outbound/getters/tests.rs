use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::compact;

mod asynchrony;
mod context;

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

    let code = compact(emit_getters_impl(&plan));

    assert!(code.contains("pubfnget_config(&self)->std::sync::Arc<Config>{<std::sync::Arc<Config>as::std::clone::Clone>::clone(&self.config)}"));
    assert!(code.contains("pubfnget_cart(&self)->Cart{<Cart>::new(<std::sync::Arc<Config>as::std::clone::Clone>::clone(&self.config))}"));
    assert!(
        code.contains(
            "pubfnget_type(&self)->Kind{<Kindas::std::clone::Clone>::clone(&self.r#type)}"
        )
    );
    assert!(code.contains(&compact(quote! {
        #[doc = "Returns a clone of `config`, built once with the container."]
        pub fn get_config
    })));
    assert!(code.contains(&compact(quote! {
        #[doc = "Builds a new `cart` for this call."]
        pub fn get_cart
    })));
    assert!(code.contains(&compact(quote! {
        #[doc = "Returns a clone of `type`, built once with the container."]
        pub fn get_type
    })));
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

    let code = compact(emit_getters_impl(&plan));

    assert!(code.contains("#[allow(private_interfaces)]pubfnget_db(&self)->Arc<Db>"));
    assert!(code.contains(&compact(quote! {
        #[doc = "Returns a clone of `dynamic`, built once with the container."]
        pub fn get_dynamic(&self) -> Arc<dyn Database>
    })));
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

    let code = compact(emit_getters_impl(&plan));

    assert!(code.contains(&compact(quote! {
        #[doc = "Builds a new `session` for this call, or returns the error of the first field that fails to build."]
        pub fn try_get_session(&self) -> ::std::result::Result<Session, ::snapfit::BuildError>
    })));
    assert!(code.contains(&compact(quote! {
        #[doc = "Builds a new `report` for this call, or returns the error of the first field that fails to build."]
        pub fn try_get_report(&self) -> ::std::result::Result<Report, ::snapfit::BuildError>
    })));
    assert!(code.contains(
        "BuildError>{::std::result::Result::Ok(match{let__snapfit_built=<Session>::new("
    ));
    assert!(code.contains(
        "BuildError>{::std::result::Result::Ok(<Report>::new(match{let__snapfit_built=<Session>::new("
    ));
    assert!(code.contains("pubfnget_receipt(&self)->Receipt{<Receipt>::new("));
    assert!(!code.contains("fnget_session("));
    assert!(!code.contains("fnget_report("));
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

    let code = compact(emit_getters_impl(&plan));

    assert!(code.contains(&compact(quote! {
        #[doc = "Returns a provider that makes a new `cart` whenever it is asked."]
        pub fn get_cart_provider(&self) -> ShopCartProvider {
            ShopCartProvider {
                config: <std::sync::Arc<Config> as ::std::clone::Clone>::clone(&self.config)
            }
        }
    })));
    assert!(!code.contains("get_config_provider"));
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

    let code = compact(emit_getters_impl(&plan));

    assert!(code.contains(&compact(quote! {
        pub fn try_get_session(&self) -> ::std::result::Result<Session, AppSessionError>
    })));
    assert!(code.contains(&compact(quote! {
        pub fn try_get_report(&self) -> ::std::result::Result<Report, AppReportError>
    })));
    assert!(code.contains(&compact(quote! {
        pub fn try_get_dashboard(&self) -> ::std::result::Result<Dashboard, ::snapfit::BuildError>
    })));
    assert!(
        code.contains("return::std::result::Result::Err(AppReportError::Session(__snapfit_error))")
    );
    assert!(
        code.contains(
            "return::std::result::Result::Err(AppSessionError::Session(__snapfit_error))"
        )
    );
}
