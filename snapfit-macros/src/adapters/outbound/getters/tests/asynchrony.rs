use rstest::rstest;

use super::*;
use crate::adapters::outbound::test_support::shop_with_an_async_session;

#[test]
fn an_async_transient_and_one_made_async_by_its_chain_have_async_getters_awaiting_the_build() {
    let code = compact(emit_getters_impl(&shop_with_an_async_session()));

    assert!(code.contains("pubasyncfnget_session(&self)->Session{<Session>::new(<Arc<Vault>as::std::clone::Clone>::clone(&self.vault)).await}"));
    assert!(code.contains("pubasyncfnget_report(&self)->Report{<Report>::new(<Session>::new(<Arc<Vault>as::std::clone::Clone>::clone(&self.vault)).await)}"));
    assert!(code.contains("pubfnget_receipt(&self)->Receipt"));
    assert!(code.contains("pubfnget_terminal(&self)->Arc<Terminal>"));
    assert!(code.contains("pubfnget_session_provider(&self)->ShopSessionProvider"));
}

#[test]
fn an_async_fallible_transient_has_an_async_try_get() {
    let plan = plan_for(parse_quote! {
        struct Shop {
            #[transient(async = true, fallible = true)]
            session: Session,
        }
    });

    let code = compact(emit_getters_impl(&plan));

    assert!(code.contains(
        "pubasyncfntry_get_session(&self)->::std::result::Result<Session,::snapfit::BuildError>"
    ));
    assert!(code.contains("<Session>::new().await"));
}

#[test]
fn an_async_getter_borrows_its_context_across_the_await() {
    let plan = plan_for(parse_quote! {
        struct Shop {
            #[transient(context = &Choice, async = true)]
            session: Session,
        }
    });

    let code = compact(emit_getters_impl(&plan));

    assert!(code.contains("pubasyncfnget_session(&self,context:&Choice)->Session"));
}

#[rstest]
#[case::by_a_constructor(
    quote!(#[transient(build = constructor(open), async = true)] session: Session,),
    "pubasyncfnget_session(&self)->Session{<Session>::open().await}"
)]
#[case::by_its_implementation(
    quote!(#[transient(implementation = Disk, async = true)] reader: Arc<dyn Reader>,),
    "pubasyncfnget_reader(&self)->Arc<dynReader>{{let__snapfit_implementation=::std::sync::Arc::new(<Disk>::new().await);__snapfit_implementation}}"
)]
#[case::with_an_owned_context_moved_into_its_future(
    quote!(
        #[transient(context = Request, async = true)] session: Session,
        #[transient(deps = [session], context = Request)] report: Report,
    ),
    "pubasyncfnget_report(&self,context:Request)->Report{<Report>::new(<Session>::new().await)}"
)]
fn an_async_transient_is_awaited_however_it_is_built(
    #[case] fields: TokenStream,
    #[case] expected: &str,
) {
    let plan = plan_for(parse_quote!(struct Shop { #fields }));

    let code = compact(emit_getters_impl(&plan));

    assert!(code.contains(expected), "{code}");
}
