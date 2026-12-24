use proc_macro2::{Delimiter, Group, Span, TokenStream, TokenTree};
use quote::quote;
use rstest::rstest;

use super::{container_self, path_naming_container, type_naming_container};

fn shop() -> proc_macro2::Ident {
    proc_macro2::Ident::new("Shop", Span::call_site())
}

/// Each `Self` in the items given names the container, at any depth of a
/// type, a path, an expression or a macro's tokens; `self`, words that only
/// contain `Self`, a receiver, and a `Self` in an item nested in them, which
/// names that item, stay as written.
#[rstest]
#[case::bare(quote!(type T = Self;), "type T = Shop ;")]
#[case::in_a_generic(quote!(type T = Tag<Self>;), "type T = Tag < Shop > ;")]
#[case::in_a_path(quote!(const C: () = Self::make();), "const C : () = Shop :: make () ;")]
#[case::through_a_module_named_union(
    quote!(type T = union::Tag<Self>;),
    "type T = union :: Tag < Shop > ;"
)]
#[case::in_an_impl_trait_return(
    quote!(trait F { fn f() -> impl Into<Tag<Self>>; }),
    "trait F { fn f () -> impl Into < Tag < Shop > > ; }"
)]
#[case::in_a_macro(quote!(type T = tag_of!([Self], Self);), "type T = tag_of ! ([Shop] , Shop) ;")]
#[case::receiver_and_other_words(
    quote!(impl P { fn get(&self) -> SelfTag { self.selfish() } }),
    "impl P { fn get (& self) -> SelfTag { self . selfish () } }"
)]
#[case::nested_impl_with_generics(
    quote!(type T = Label<{ struct K<A, B>(A, B); impl<A, B> K<A, B> { fn f(self) -> Self { self } } Self::V }>;),
    "type T = Label < { struct K < A , B > (A , B) ; impl < A , B > K < A , B > { fn f (self) -> Self { self } } Shop :: V } > ;"
)]
#[case::nested_items_with_where_clauses(
    quote!(type T = Label<{ trait W where Self: Sized, { fn f() -> Self; } enum E { A(Box<Self>) } Self::V }>;),
    "type T = Label < { trait W where Self : Sized , { fn f () -> Self ; } enum E { A (Box < Self >) } Shop :: V } > ;"
)]
#[case::empty(quote!(), "")]
fn each_self_outside_a_nested_item_names_the_container(
    #[case] items: TokenStream,
    #[case] expected: &str,
) {
    assert_eq!(container_self(items, &shop()).to_string(), expected);
}

/// A type a `macro_rules!` passed as a `$t:ty`, which arrives in a group
/// without delimiters, is read like any other.
#[test]
fn a_self_in_a_type_a_macro_passed_names_the_container() {
    let passed = TokenTree::Group(Group::new(Delimiter::None, quote!(Tag<Self>)));
    let items = quote!(type T = #passed;);

    assert_eq!(
        container_self(items, &shop()).to_string(),
        "type T = Tag < Shop > ;"
    );
}

/// What is not a list of items is left as it is.
#[test]
fn tokens_that_are_not_items_stay_as_written() {
    assert_eq!(
        container_self(quote!(Tag<Self>), &shop()).to_string(),
        "Tag < Self >"
    );
}

/// A trait's path, with `Self` among its arguments, names the container,
/// for the items of snapfit's own it is written into, except in an item
/// nested in an argument; within a macro's tokens every `Self` is renamed.
#[rstest]
#[case::arguments(syn::parse_quote!(store::Keeper<Self, Tag<Self>>), "store :: Keeper < Shop , Tag < Shop > >")]
#[case::projection(syn::parse_quote!(Keeper<<Self as Named>::Tag>), "Keeper < < Shop as Named > :: Tag >")]
#[case::function_pointer(syn::parse_quote!(Keeper<fn(&Self) -> Self>), "Keeper < fn (& Shop) -> Shop >")]
#[case::nested_item(
    syn::parse_quote!(Keeper<[Self; { struct S; impl S { const N: usize = { let _ = Self; 1 }; } S::N }]>),
    "Keeper < [Shop ; { struct S ; impl S { const N : usize = { let _ = Self ; 1 } ; } S :: N }] >"
)]
#[case::macro_argument(syn::parse_quote!(Keeper<tag_of!(Self)>), "Keeper < tag_of ! (Shop) >")]
fn a_self_in_a_path_s_arguments_names_the_container(
    #[case] path: syn::Path,
    #[case] expected: &str,
) {
    let renamed = path_naming_container(&path, &shop());

    assert_eq!(
        quote::ToTokens::to_token_stream(&renamed).to_string(),
        expected
    );
}

#[rstest]
#[case::bare(quote!(Self), "Shop")]
#[case::in_a_generic(quote!(Tag<Self, u8>), "Tag < Shop , u8 >")]
#[case::in_a_macro(quote!(tag_of!(Self)), "tag_of ! (Shop)")]
#[case::in_a_nested_impl(
    quote!(Label<{ impl K { fn f(self) -> Self { self } } Self::V }>),
    "Label < { impl K { fn f (self) -> Self { self } } Shop :: V } >"
)]
fn each_self_of_a_type_names_the_container(#[case] ty: TokenStream, #[case] expected: &str) {
    let ty = syn::parse2(ty).unwrap();

    let named = type_naming_container(&ty, &shop());

    assert_eq!(quote!(#named).to_string(), expected);
}
