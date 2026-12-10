use rstest::{Context, rstest};

use super::*;
use crate::adapters::outbound::test_support::shop_with_an_async_session;

/// The receipt, which receives no async value, keeps a sync getter, and so
/// does the terminal, a singleton holding the session's provider.
#[test]
fn an_async_transient_and_one_made_async_by_its_chain_have_async_getters_awaiting_the_build() {
    insta::assert_snapshot!(pretty(emit_getters_impl(&shop_with_an_async_session())));
}

/// The case of a builder that can fail also shows the result of its
/// awaited finish checked before the value is returned.
#[rstest]
#[case::by_a_constructor(parse_quote! {
    struct Shop {
        #[transient(build = constructor(open), async = true)]
        session: Session,
    }
})]
#[case::by_its_implementation(parse_quote! {
    struct Shop {
        #[transient(implementation = Disk, async = true)]
        reader: Arc<dyn Reader>,
    }
})]
#[case::by_a_builder_that_can_fail(parse_quote! {
    struct Depot {
        #[transient(async = true, fallible = true, build = builder(start = label, finish = ship))]
        parcel: Parcel,
    }
})]
fn an_async_transient_s_getter_awaits_what_builds_it_however_it_is_built(
    #[case] item: syn::ItemStruct,
    #[context] context: Context,
) {
    insta::with_settings!({ snapshot_suffix => context.description.unwrap() }, {
        insta::assert_snapshot!(pretty(emit_getters_impl(&plan_for(item))));
    });
}

/// With an owned context, the report, which receives a fresh async session,
/// has an async getter too.
#[rstest]
#[case::that_can_fail(parse_quote! {
    struct Shop {
        #[transient(async = true, fallible = true)]
        session: Session,
    }
})]
#[case::with_a_borrowed_context(parse_quote! {
    struct Shop {
        #[transient(context = &Choice, async = true)]
        session: Session,
    }
})]
#[case::with_an_owned_context(parse_quote! {
    struct Shop {
        #[transient(context = Request, async = true)]
        session: Session,
        #[transient(deps = [session], context = Request)]
        report: Report,
    }
})]
fn an_async_getter_keeps_the_try_get_and_the_context_a_sync_one_has(
    #[case] item: syn::ItemStruct,
    #[context] context: Context,
) {
    insta::with_settings!({ snapshot_suffix => context.description.unwrap() }, {
        insta::assert_snapshot!(pretty(emit_getters_impl(&plan_for(item))));
    });
}
