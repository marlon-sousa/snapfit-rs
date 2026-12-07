use syn::parse_quote;

use super::*;

#[test]
fn a_singleton_s_factory_receives_a_documented_provider_of_each_transient_it_lists() {
    let plan = plan_for(parse_quote! {
        pub struct Shop {
            #[singleton]
            config: Arc<Config>,
            #[transient(deps = [config])]
            cart: Cart,
            #[transient(deps = [cart], build = factory)]
            receipt: Receipt,
            #[singleton(deps = [config, cart], build = factory)]
            checkout: Arc<Checkout>,
        }
    });

    let code = compact(emit_factories(&plan));

    assert!(code.contains(&compact(quote::quote! {
        pub struct ShopCheckoutInputs {
            #[doc = "The container's `config`."]
            pub config: Arc<Config>,
            #[doc = "A provider of the container's `cart`."]
            pub cart: ShopCartProvider,
        }
    })));
    assert!(code.contains(&compact(quote::quote! {
        pub struct ShopReceiptInputs {
            #[doc = "The container's `cart`."]
            pub cart: Cart,
        }
    })));
}

#[test]
fn a_transient_s_factory_receives_the_provider_of_a_transient_with_a_context() {
    let plan = plan_for(parse_quote! {
        pub struct Desk {
            #[transient(context = &Guest, build = factory)]
            greeting: Greeting,
            #[transient(deps = [greeting], context = &Booking, build = factory)]
            confirmation: Confirmation,
        }
    });

    let code = compact(emit_factories(&plan));

    assert!(
        code.contains(&compact(quote::quote! {
            pub struct DeskConfirmationInputs<'a> {
                #[doc = "A provider of the container's `greeting`."]
                pub greeting: DeskGreetingProvider,
                #[doc = "The context the caller passed to build `confirmation` with."]
                pub context: &'a Booking,
            }
        })),
        "{code}"
    );
}
