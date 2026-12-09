use quote::quote;
use syn::parse_quote;

use super::*;
use crate::adapters::outbound::expr::construct;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::{compact, pretty};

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

/// Each provider has the container's visibility, holds clones of the
/// singletons of its chain, builds the chain afresh from them in its `get`,
/// and its `Debug` shows its name alone.
#[test]
fn every_transient_has_a_provider_holding_clones_of_the_singletons_of_its_chain_and_no_singleton_does()
 {
    insta::assert_snapshot!(pretty(emit_providers(&shop())));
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

    insta::assert_snapshot!(pretty(emit_providers(&plan)));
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

    insta::assert_snapshot!(pretty(emit_providers(&plan)));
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

    insta::assert_snapshot!(pretty(emit_providers(&plan)));
}
