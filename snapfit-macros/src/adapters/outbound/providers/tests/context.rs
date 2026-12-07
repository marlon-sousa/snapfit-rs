use quote::quote;
use syn::parse_quote;

use super::super::emit_providers;
use crate::adapters::outbound::getters::emit_getters_impl;
use crate::adapters::outbound::test_support::plan_for;
use crate::adapters::syntax::Plan;
use crate::test_support::compact;

fn desk() -> Plan {
    plan_for(parse_quote! {
        struct Desk {
            #[transient(context = &Guest, build = factory)]
            greeting: Greeting,
            #[transient(context = &Guest)]
            key: RoomKey,
            #[transient(deps = [greeting])]
            bellhop: Bellhop,
            #[transient(deps = [greeting], context = &Visitor)]
            usher: Usher,
        }
    })
}

#[test]
fn a_provider_s_get_takes_the_context_and_passes_it_to_the_factory() {
    let code = compact(emit_providers(&desk()));

    assert!(
        code.contains(&compact(quote! {
            pub fn get(&self, context: &Guest) -> Greeting {
                <Desk as DeskFactories>::build_greeting(DeskGreetingInputs { context })
            }
        })),
        "{code}"
    );
}

#[test]
fn a_leaf_s_provider_drops_the_context_its_new_does_not_take() {
    let code = compact(emit_providers(&desk()));

    assert!(
        code.contains(&compact(quote! {
            pub fn get(&self, context: &Guest) -> RoomKey {
                let _ = context;
                <RoomKey>::new()
            }
        })),
        "{code}"
    );
}

#[test]
fn a_transient_with_no_context_or_another_receives_the_provider() {
    let code = compact(emit_getters_impl(&desk()));

    assert!(
        code.contains(&compact(quote! {
            pub fn get_bellhop(&self) -> Bellhop {
                <Bellhop>::new(DeskGreetingProvider {})
            }
        })),
        "{code}"
    );
    assert!(
        code.contains(&compact(quote! {
            pub fn get_usher(&self, context: &Visitor) -> Usher {
                let _ = context;
                <Usher>::new(DeskGreetingProvider {})
            }
        })),
        "{code}"
    );
}
