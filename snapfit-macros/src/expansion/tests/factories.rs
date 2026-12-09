use quote::quote;

use super::*;

#[test]
fn a_factory_field_adds_the_factories_trait_and_new_calls_it() {
    let tokens = expand_attribute(
        quote!(),
        quote! {
            pub struct Shop {
                #[singleton]
                config: Arc<Config>,
                #[singleton(deps = [config], build = factory)]
                payments: Arc<dyn PaymentGateway>,
            }
        },
        FeatureGate::Stable,
    );

    insta::assert_snapshot!(pretty(tokens));
}
