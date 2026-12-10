//! The method of an async field, an `async fn` beside the plain ones.

use rstest::{Context, rstest};
use syn::parse_quote;

use super::super::emit_factories;
use crate::adapters::outbound::test_support::{plan_for, plan_with_settings};
use crate::test_support::pretty;

/// Also shows that the trait carries no `#[allow(async_fn_in_trait)]`.
#[rstest]
#[case::beside_a_sync_factory(parse_quote! {
    pub struct Kitchen {
        #[singleton]
        config: Arc<Config>,
        #[singleton(deps = [config], async = true, build = factory)]
        pantry: Arc<Pantry>,
        #[singleton(build = factory)]
        menu: Arc<Menu>,
    }
})]
#[case::of_a_transient(parse_quote! {
    pub struct Counter {
        #[singleton]
        roll: Arc<TicketRoll>,
        #[transient(deps = [roll], async = true, build = factory)]
        ticket: Ticket,
    }
})]
#[case::that_can_fail(parse_quote! {
    pub struct Canteen {
        #[singleton(async = true, fallible = true, build = factory)]
        stove: Arc<Stove>,
    }
})]
#[case::not_for_an_async_field_built_otherwise(parse_quote! {
    pub struct Kitchen {
        #[singleton(async = true)]
        pantry: Arc<Pantry>,
        #[singleton(build = factory)]
        menu: Arc<Menu>,
    }
})]
#[case::not_when_only_its_fresh_value_is_async(parse_quote! {
    pub struct Counter {
        #[transient(async = true)]
        ticket: Ticket,
        #[transient(deps = [ticket], build = factory)]
        receipt: Receipt,
    }
})]
fn the_method_is_async_exactly_when_its_own_build_is(
    #[case] item: syn::ItemStruct,
    #[context] context: Context,
) {
    insta::with_settings!({ snapshot_suffix => context.description.unwrap() }, {
        insta::assert_snapshot!(pretty(emit_factories(&plan_for(item))));
    });
}

/// Also shows that a field's own `async = false` wins over the default.
#[test]
fn a_field_made_async_by_field_defaults_gets_an_async_method() {
    let plan = plan_with_settings(
        quote::quote!(field_defaults(async = true)),
        parse_quote! {
            pub struct Kitchen {
                #[singleton(build = factory)]
                pantry: Arc<Pantry>,
                #[singleton(async = false, build = factory)]
                menu: Arc<Menu>,
            }
        },
    );

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
}
