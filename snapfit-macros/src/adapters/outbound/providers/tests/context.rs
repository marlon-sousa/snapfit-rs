use syn::parse_quote;

use super::super::emit_providers;
use crate::adapters::outbound::test_support::plan_for;
use crate::adapters::syntax::Plan;
use crate::test_support::pretty;

fn desk() -> Plan<'static> {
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

/// `greeting`'s `get` passes its context to the factory; `key`, whose `new`
/// takes none, and `usher`, whose chain takes none, drop theirs; `bellhop`
/// and `usher` are passed `greeting`'s provider.
#[test]
fn a_provider_s_get_takes_the_context_and_passes_it_to_the_factory_or_drops_it() {
    insta::assert_snapshot!(pretty(emit_providers(&desk())));
}
