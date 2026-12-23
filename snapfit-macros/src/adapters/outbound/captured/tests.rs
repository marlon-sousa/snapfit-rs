use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::{plan_for, step};
use crate::test_support::compact;

// Which edition's rules the spans give is pinned by the scenarios that
// compile a container in each edition.
#[rstest]
#[case::written_out(parse_quote!(Greeting), quote!(Greeting))]
#[case::an_impl_trait(parse_quote!(impl Display), quote!(impl (Display)))]
#[case::in_parentheses_already(parse_quote!(impl (Display)), quote!(impl (Display)))]
#[case::with_two_traits(parse_quote!(impl Display + Send), quote!(impl Display + (Send)))]
#[case::with_a_lifetime_last(
    parse_quote!(impl Display + 'static),
    quote!(impl Display + 'static)
)]
#[case::with_a_plus_last(parse_quote!(impl Display +), quote!(impl (Display)))]
#[case::with_a_use_of_its_own(
    parse_quote!(impl Display + use<>),
    quote!(impl Display + use<>)
)]
#[case::inside_a_type(parse_quote!(Option<impl Display>), quote!(Option<impl (Display)>))]
#[case::inside_another(
    parse_quote!(impl Iterator<Item = impl Display>),
    quote!(impl (Iterator<Item = impl (Display)>))
)]
#[case::behind_a_reference(
    parse_quote!(&'static impl Display),
    quote!(&'static impl (Display))
)]
#[case::binding_a_lifetime(
    parse_quote!(impl for<'a> Fn(&'a str) -> String),
    quote!(impl (for<'a> Fn(&'a str) -> String))
)]
#[case::beside_a_function_pointer(
    parse_quote!((fn() -> impl Display, impl Display)),
    quote!((fn() -> impl Display, impl (Display)))
)]
#[case::returning_another(
    parse_quote!(impl Fn(u8) -> impl Display),
    quote!(impl (Fn(u8) -> impl Display))
)]
#[case::in_a_qualified_path(
    parse_quote!(<u8 as Two<impl Display>>::Out<impl Display>),
    quote!(<u8 as Two<impl Display>>::Out<impl (Display)>)
)]
#[case::before_the_last_name_of_a_path(
    parse_quote!((Vec<impl Display>::Item, std::vec::Vec<impl Display>)),
    quote!((Vec<impl Display>::Item, std::vec::Vec<impl (Display)>))
)]
#[case::in_an_array_length(
    parse_quote!([impl Display; size_of::<impl Display>()]),
    quote!([impl (Display); size_of::<impl Display>()])
)]
fn an_impl_trait_rustc_takes_ends_with_the_parentheses_of_its_last_trait_or_with_what_it_writes(
    #[case] written: syn::Type,
    #[case] expected: TokenStream,
) {
    let plan = plan_for(parse_quote! {
        struct Desk {
            #[transient(context = &Guest, build = factory)]
            value: #written,
        }
    });

    let returned = returned_type(step(&plan, "value"));

    assert_eq!(compact(returned.to_token_stream()), compact(expected));
}
