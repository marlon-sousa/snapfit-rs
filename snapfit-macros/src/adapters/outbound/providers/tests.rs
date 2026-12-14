use quote::quote;
use rstest::{Context, rstest};
use syn::parse_quote;

use super::*;
use crate::adapters::outbound::expr::construct;
use crate::adapters::outbound::test_support::{plan_for, plan_with_settings};
use crate::domain::{Execution, FreshValues};
use crate::test_support::{compact, pretty};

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

/// Each provider has the container's visibility, holds clones of the
/// singletons of its chain, builds the chain afresh from them in its `get`,
/// its `Clone` clones each singleton it holds at the singleton's type, and
/// its `Debug` shows its name alone.
#[test]
fn every_transient_has_a_provider_and_no_singleton_does() {
    insta::assert_snapshot!(pretty(emit_providers(&shop())));
}

#[test]
fn a_singleton_is_passed_a_provider_built_from_the_locals_of_new() {
    let plan = shop();
    let site = Site {
        container: plan.syntax,
        source: ValueSource::Locals,
        errors: ErrorTarget::Boxed,
        fresh: FreshValues::OneAfterAnother,
        body: Execution::Sync,
    };
    let checkout = crate::adapters::outbound::test_support::step(&plan, "checkout");

    let code = compact(construct(checkout, site));

    assert_eq!(
        code,
        compact(quote! {
            ::std::sync::Arc::new({
                let __snapfit_unchecked = <Checkout>::new(ShopCartProvider {
                    config: <Arc<ShopConfig> as ::std::clone::Clone>::clone(&__snapfit_config),
                    prices: <Prices as ::std::clone::Clone>::clone(&__snapfit_prices)
                });
                {
                    let __snapfit_checked: Checkout;
                    (__snapfit_checked,) = (__snapfit_unchecked,);
                    __snapfit_checked
                }
            })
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

/// A provider's `get` joins and drains the fresh values of its chain as
/// the getter does, here with the getter's typed error and an owned context
/// cloned into the first future.
#[test]
fn a_provider_s_get_drains_its_joined_fresh_values_as_its_getter_does() {
    let plan = plan_with_settings(
        quote!(concurrent_build = true),
        parse_quote! {
            struct Agency {
                #[transient(async = true, build = factory, context = Choice)]
                quote: Quote,
                #[transient(async = true, fallible = true, error = RateDown, build = factory, context = Choice)]
                rate: Rate,
                #[transient(deps = [quote, rate], context = Choice)]
                booking: Booking,
            }
        },
    );

    insta::assert_snapshot!(pretty(emit_providers(&plan)));
}

/// `Self` in a field's type names the container, or its hidden alias when
/// the container is deprecated, in the provider's fields, `Clone` and `get`,
/// where it would otherwise name the provider; a `Self` in an item of its
/// own, in a const block, still names that item.
#[rstest]
#[case::plain(parse_quote! {
    pub struct Shop {
        #[singleton]
        registry: Arc<Tag<Self>>,
        #[transient]
        tag: Tag<Self>,
        #[transient(deps = [tag, registry])]
        label: Label<{ struct Size; impl Size { const fn of() -> Self { Size } } 2 }>,
    }
})]
#[case::deprecated(parse_quote! {
    #[deprecated]
    pub struct Shop {
        #[singleton]
        registry: Arc<Tag<Self>>,
        #[transient(deps = [registry])]
        tag: Tag<Self>,
    }
})]
fn a_self_in_a_field_s_type_names_the_container_in_its_provider(
    #[case] item: syn::ItemStruct,
    #[context] context: Context,
) {
    insta::with_settings!({ snapshot_suffix => context.description.unwrap() }, {
        insta::assert_snapshot!(pretty(emit_providers(&plan_for(item))));
    });
}
