use quote::quote;
use syn::parse_quote;

use super::*;
use crate::adapters::outbound::expr::construct;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::compact;

mod asynchrony;
mod context;

fn shop() -> Plan<'static> {
    plan_for(parse_quote! {
        pub(crate) struct Shop {
            #[singleton]
            config: Arc<ShopConfig>,
            #[singleton]
            prices: Prices,
            #[transient(deps = [config, prices])]
            basket: Basket,
            #[transient(deps = [basket, config])]
            cart: Cart,
            #[singleton(deps = [cart])]
            checkout: Arc<Checkout>,
        }
    })
}

#[test]
fn a_provider_holds_clones_of_the_singletons_of_its_chain_with_the_container_s_visibility() {
    let code = compact(emit_providers(&shop()));

    assert!(code.contains(&compact(quote! {
        #[doc = "Makes a new `cart` of `Shop` on every call of `get`, from the singletons it holds."]
        #[derive(::std::clone::Clone)]
        #[allow(dead_code)]
        pub(crate) struct ShopCartProvider {
            config: Arc<ShopConfig>,
            prices: Prices,
        }
    })));
}

#[test]
fn a_provider_s_debug_shows_its_name_alone() {
    let code = compact(emit_providers(&shop()));

    assert!(code.contains(&compact(quote! {
        impl ::std::fmt::Debug for ShopCartProvider {
            fn fmt(&self, __snapfit_formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                __snapfit_formatter.debug_struct("ShopCartProvider").finish_non_exhaustive()
            }
        }
    })));
}

#[test]
fn a_provider_s_get_builds_the_chain_afresh_from_the_singletons_it_holds() {
    let code = compact(emit_providers(&shop()));

    assert!(code.contains(&compact(quote! {
        #[doc = "Builds a new `cart` for this call."]
        pub fn get(&self) -> Cart {
            <Cart>::new(
                <Basket>::new(
                    <Arc<ShopConfig> as ::std::clone::Clone>::clone(&self.config),
                    <Prices as ::std::clone::Clone>::clone(&self.prices)
                ),
                <Arc<ShopConfig> as ::std::clone::Clone>::clone(&self.config)
            )
        }
    })));
}

#[test]
fn every_transient_has_a_provider_and_no_singleton_does() {
    let code = compact(emit_providers(&shop()));

    assert!(code.contains("structShopBasketProvider{config:Arc<ShopConfig>,prices:Prices,}"));
    assert!(code.contains("structShopCartProvider"));
    assert!(!code.contains("ShopConfigProvider"));
    assert!(!code.contains("ShopCheckoutProvider"));
}

#[test]
fn a_singleton_is_passed_a_provider_built_from_the_locals_of_new() {
    let plan = shop();
    let site = Site {
        container: plan.syntax,
        source: ValueSource::Locals,
        errors: ErrorTarget::Boxed,
    };
    let checkout = crate::adapters::outbound::test_support::step(&plan, "checkout");

    let code = compact(construct(checkout, site));

    assert_eq!(
        code,
        compact(quote! {
            ::std::sync::Arc::new(<Checkout>::new(ShopCartProvider {
                config: <Arc<ShopConfig> as ::std::clone::Clone>::clone(&__snapfit_config),
                prices: <Prices as ::std::clone::Clone>::clone(&__snapfit_prices)
            }))
        })
    );
}

#[test]
fn a_provider_s_name_drops_r_hash_and_is_pascal_case() {
    let container: syn::Ident = parse_quote!(Shop);
    let field: syn::Ident = parse_quote!(r#gift_card);

    assert_eq!(provider_ident(&container, &field), "ShopGiftCardProvider");
}

#[test]
fn a_dispatched_transient_s_get_allows_a_more_private_implementation() {
    let plan = plan_for(parse_quote! {
        #[static_dispatch_for(Database as Db)]
        pub struct App {
            #[transient(implementation = MySql)]
            db: Arc<Db>,
        }
    });

    let code = compact(emit_providers(&plan));

    assert!(code.contains("#[allow(private_interfaces)]pubfnget(&self)->Arc<Db>"));
}

#[test]
fn the_provider_of_a_transient_that_can_fail_returns_what_its_getter_returns() {
    let plan = plan_for(parse_quote! {
        struct Office {
            #[singleton]
            stock: Arc<Stock>,
            #[transient(deps = [stock], fallible = true)]
            ticket: Ticket,
        }
    });

    let code = compact(emit_providers(&plan));

    assert!(code.contains(&compact(quote! {
        #[doc = "Builds a new `ticket` for this call, or returns the error of the first field that fails to build."]
        pub fn get(&self) -> ::std::result::Result<Ticket, ::snapfit::BuildError>
    })));
    assert!(
        code.contains(
            "BuildError>{::std::result::Result::Ok(match{let__snapfit_built=<Ticket>::new("
        )
    );
}

#[test]
fn the_provider_of_a_transient_whose_chain_names_every_error_returns_its_getter_s_enum() {
    let plan = plan_for(parse_quote! {
        struct Office {
            #[singleton]
            stock: Arc<Stock>,
            #[transient(deps = [stock], fallible = true, error = SoldOut)]
            ticket: Ticket,
        }
    });

    let code = compact(emit_providers(&plan));

    assert!(code.contains(&compact(quote! {
        pub fn get(&self) -> ::std::result::Result<Ticket, OfficeTicketError>
    })));
    assert!(
        code.contains(
            "return::std::result::Result::Err(OfficeTicketError::Ticket(__snapfit_error))"
        )
    );
}
