use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::*;

fn accounts(field_key: TokenStream) -> TokenStream {
    quote! {
        #[static_dispatch_for(Ledger as Ledgers)]
        #[extend_static_dispatch(Ledgers, [Fake])]
        #[extend_static_dispatch(Ledgers, [Spare])]
        pub struct Accounts {
            #[singleton(#field_key)]
            main: Arc<Ledgers>,
        }
    }
}

#[test]
fn a_dispatched_type_becomes_an_alias_with_the_container_s_visibility_and_its_checks() {
    let tokens = container_attribute(quote!(), accounts(quote!(implementation = Disk)));
    let code = compact(tokens.clone());

    assert!(compile_errors(&tokens).is_empty());
    assert!(code.contains(
        "#[allow(private_interfaces)]pubtypeLedgers=::snapfit::__private::Either<Disk,::snapfit::__private::Either<Fake,::snapfit::__private::Only<Spare>>>;"
    ));
    assert!(code.contains("__snapfit_dispatches::<Ledgers>"));
    assert!(code.contains("__snapfit_implements::<Spare>"));
    assert!(code.contains("::std::sync::Arc::new(<Ledgers>::of(<Disk>::new()))"));
    assert!(!code.contains("#[static_dispatch_for("));
}

#[test]
fn a_refused_container_keeps_its_alias_so_that_its_fields_still_name_a_type() {
    let tokens = container_attribute(quote!(), accounts(quote!()));
    let code = compact(tokens.clone());

    assert_eq!(compile_errors(&tokens).len(), 1);
    assert!(code.contains(
        "pubtypeLedgers=::snapfit::__private::Either<Fake,::snapfit::__private::Only<Spare>>;"
    ));
    assert!(code.contains("pubstructAccounts{main:Arc<Ledgers>,}"));
}

#[test]
fn a_container_whose_fields_cannot_be_read_still_writes_each_alias_with_what_reads() {
    let input = quote! {
        #[static_dispatch_for(Ledger as Ledgers)]
        #[static_dispatch_for(Clock as Clocks)]
        #[static_dispatch_for(Store as Stores, extra = [Memory])]
        pub struct Accounts {
            #[singleton(bogus)]
            main: Arc<Ledgers>,
            #[singleton(implementation = Disk)]
            backup: Arc<Ledgers>,
            #[singleton(build = factory, implementations = [Fake])]
            chosen: Arc<Ledgers>,
            clock: Arc<Clocks>,
        }
    };

    let tokens = container_attribute(quote!(), input);
    let code = compact(tokens.clone());

    assert_eq!(
        compile_errors(&tokens).len(),
        3,
        "{:?}",
        compile_errors(&tokens)
    );
    assert!(code.contains(
        "pubtypeLedgers=::snapfit::__private::Either<Disk,::snapfit::__private::Only<Fake>>;"
    ));
    assert!(code.contains("pubtypeClocks=();"));
    assert!(code.contains("pubtypeStores=();"));
}

fn fallible_accounts() -> TokenStream {
    quote! {
        #[static_dispatch_for(Ledger as Ledgers)]
        pub struct Accounts {
            #[singleton(implementation = Disk)]
            main: Arc<Ledgers>,

            #[singleton(fallible = true)]
            config: Config,
        }
    }
}

#[rstest]
#[case::dispatched(quote!(crate = di), accounts(quote!(implementation = Disk)))]
#[case::fallible(quote!(crate = di), fallible_accounts())]
#[case::async_(quote!(crate = di), accounts(quote!(implementation = Disk, async = true)))]
#[case::async_and_fallible(
    quote!(crate = di),
    accounts(quote!(implementation = Disk, async = true, fallible = true))
)]
#[case::refused(quote!(mode = "threaded", crate = di), accounts(quote!()))]
fn the_crate_setting_is_the_path_every_item_reaches_snapfit_through(
    #[case] args: TokenStream,
    #[case] input: TokenStream,
) {
    let code = compact(container_attribute(args, input));

    assert!(!code.contains("::snapfit::"), "{code}");
    assert!(code.contains("=di::__private::"), "{code}");
}

#[rstest]
#[case::async_(quote!(), "impldi::AsyncContainerforAccounts")]
#[case::async_and_fallible(quote!(fallible = true), "impldi::AsyncFallibleContainerforAccounts")]
fn an_async_container_reaches_its_trait_through_the_crate_setting(
    #[case] settings: TokenStream,
    #[case] expected: &str,
) {
    let input = accounts(quote!(implementation = Disk, async = true, #settings));

    let code = compact(container_attribute(quote!(crate = di), input));

    assert!(code.contains(expected), "{code}");
}
