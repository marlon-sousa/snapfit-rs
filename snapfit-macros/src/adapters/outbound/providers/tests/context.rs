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

/// `greeting`'s factory and `usher`'s chain are passed the context `get`
/// takes; `key`, a leaf whose `new` takes none, drops it.
#[test]
fn a_provider_s_get_takes_the_context_and_passes_it_to_the_factory_or_drops_it() {
    insta::assert_snapshot!(pretty(emit_providers(&desk())));
}
