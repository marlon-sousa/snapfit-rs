use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use crate::adapters::parsed_attribute;

/// A container whose one field is written with `attribute`.
fn container(attribute: TokenStream) -> syn::ItemStruct {
    syn::parse2(quote! {
        struct App {
            #attribute
            report: Arc<dyn Report>,
        }
    })
    .unwrap()
}

#[rstest]
#[case::an_implementation(quote!(#[singleton(implementation = (Foo<u8, 'b>, _))]))]
#[case::implementations(quote!(#[singleton(build = factory, implementations = [(Foo<u8, 'b>, _)])]))]
#[case::an_error(quote!(#[transient(fallible = true, error = (Foo<u8, 'b>, _))]))]
#[case::a_context(quote!(#[transient(context = (Foo<u8, 'b>, impl Copy))]))]
#[case::a_context_in_brackets(quote!(#[transient(context(Foo<u8, 'b>))]))]
fn a_setting_s_type_is_quoted_with_its_lifetime_where_it_was_written(
    #[case] attribute: TokenStream,
) {
    let errors = parsed_attribute(quote!(), &container(attribute)).unwrap_err();

    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(
        messages
            .iter()
            .any(|message| message.contains("Foo<u8, 'b>")),
        "{messages:?}"
    );
    assert!(
        messages.iter().all(|message| !message.contains("Foo<'b")),
        "{messages:?}"
    );
}

#[test]
fn a_crate_path_is_quoted_with_its_lifetime_where_it_was_written() {
    let errors = parsed_attribute(
        quote!(crate = a::b::<u8, 'b>),
        &container(quote!(#[singleton])),
    )
    .unwrap_err();

    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(
        messages
            .iter()
            .any(|message| message.contains("'a::b::<u8, 'b>'")),
        "{messages:?}"
    );
}

#[test]
fn an_extended_dispatch_entry_is_quoted_with_its_lifetime_where_it_was_written() {
    let input: syn::ItemStruct = syn::parse2(quote! {
        #[static_dispatch_for(Store as Stores)]
        #[extend_static_dispatch(Stores, [(Foo<u8, 'b>, _)])]
        struct App {
            #[singleton]
            config: Arc<Config>,
        }
    })
    .unwrap();

    let errors = parsed_attribute(quote!(), &input).unwrap_err();

    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(
        messages
            .iter()
            .any(|message| message.contains("(Foo<u8, 'b>, _)")),
        "{messages:?}"
    );
}

#[rstest]
#[case::fallible_beside_a_context_in_brackets(quote!(#[transient(fallible = f::<u8, 'b>(), context[Config] = Config)]))]
#[case::deps_beside_a_context_in_brackets(quote!(#[transient(deps = [f::<u8, 'b>()], context[Config] = Config)]))]
fn a_setting_s_value_is_quoted_with_its_lifetime_where_it_was_written(
    #[case] attribute: TokenStream,
) {
    let errors = parsed_attribute(quote!(), &container(attribute)).unwrap_err();

    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(
        messages
            .iter()
            .any(|message| message.contains("f::<u8, 'b>()")),
        "{messages:?}"
    );
}

#[test]
fn a_container_setting_s_value_is_quoted_with_its_lifetime_where_it_was_written() {
    let errors = parsed_attribute(
        quote!(concurrent_build = f::<u8, 'b>(), crate[di] = di),
        &container(quote!(#[singleton])),
    )
    .unwrap_err();

    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(
        messages
            .iter()
            .any(|message| message.contains("f::<u8, 'b>()")),
        "{messages:?}"
    );
}
