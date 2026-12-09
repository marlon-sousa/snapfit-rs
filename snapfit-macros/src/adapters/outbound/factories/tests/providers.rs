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

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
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

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
}
