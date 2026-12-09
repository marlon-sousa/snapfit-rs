use syn::parse_quote;

use super::super::emit_getters_impl;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::pretty;

#[test]
fn a_getter_with_a_borrowed_context_takes_it_and_passes_the_same_reference_on() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient(context = &Request, build = factory)]
            filter: Filter,
            #[transient(context = &Request, build = factory)]
            page: Page,
            #[transient(deps = [filter, page], context = &Request)]
            report: Report,
        }
    });

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

#[test]
fn an_owned_context_is_cloned_for_each_dependency_but_the_last_which_takes_it() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient(context = Query, build = factory)]
            first: Matcher,
            #[transient(context = Query, build = factory)]
            second: Matcher,
            #[transient(deps = [first, second], context = Query)]
            search: Search,
        }
    });

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

#[test]
fn a_getter_whose_value_takes_no_context_drops_it_once_the_value_is_built() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[singleton]
            config: Arc<Config>,
            #[transient(deps = [config], context = &Request)]
            stamp: Stamp,
        }
    });

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

#[test]
fn a_transient_without_a_context_passes_none_to_one_without() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient]
            cart: Cart,
            #[transient(deps = [cart])]
            order: Order,
        }
    });

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

#[test]
fn a_fallible_getter_with_a_context_tries_it_with_the_context_it_is_given() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient(context = &Request, build = factory, fallible = true)]
            filter: Filter,
            #[transient(deps = [filter], context = &Request)]
            report: Report,
        }
    });

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

#[test]
fn a_transient_with_no_context_or_another_receives_the_provider() {
    let tokens = emit_getters_impl(&plan_for(parse_quote! {
        struct Desk {
            #[transient(context = &Guest, build = factory)]
            greeting: Greeting,
            #[transient(deps = [greeting])]
            bellhop: Bellhop,
            #[transient(deps = [greeting], context = &Visitor)]
            usher: Usher,
        }
    }));

    insta::assert_snapshot!(pretty(tokens));
}
