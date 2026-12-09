use quote::quote;

use super::*;

#[test]
fn a_factory_field_adds_the_factories_trait_and_new_calls_it() {
    insta::assert_snapshot!(pretty(expand_attribute(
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
    )));
}
