//! What a method bounds `Self` by, how it is called, and `Self` written through a macro.

use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::domain::SelfBound;

#[rstest]
#[case::no_where_clause(parse_quote!(fn f(&self);), SelfBound::Sized)]
#[case::sized(
    parse_quote!(
        fn f(self)
        where
            Self: Sized;
    ),
    SelfBound::Sized
)]
#[case::sized_by_path(
    parse_quote!(
        fn f(self)
        where
            Self: ::core::marker::Sized;
    ),
    SelfBound::Sized
)]
#[case::raw_sized(
    parse_quote!(
        fn f(self)
        where
            Self: r#Sized;
    ),
    SelfBound::Sized
)]
#[case::lifetime_and_sized(
    parse_quote!(
        fn f<'a>(&'a self)
        where
            Self: 'a + Sized;
    ),
    SelfBound::Lifetime
)]
#[case::trait_bound(
    parse_quote!(
        fn f(&self)
        where
            Self: Clone;
    ),
    SelfBound::Trait
)]
#[case::sized_and_trait(
    parse_quote!(
        fn f(self)
        where
            Self: Sized + Clone;
    ),
    SelfBound::Trait
)]
fn a_where_clause_is_read_as_its_strongest_bound_on_self(
    #[case] method: syn::TraitItemFn,
    #[case] self_bound: SelfBound,
) {
    assert_eq!(shape(method).self_bound, self_bound);
}

#[rstest]
#[case::plain(parse_quote!(fn f(&self);), Execution::Sync, Safety::Safe)]
#[case::async_method(parse_quote!(async fn f(&self);), Execution::Async, Safety::Safe)]
#[case::unsafe_method(parse_quote!(unsafe fn f(&self);), Execution::Sync, Safety::Unsafe)]
#[case::async_unsafe(parse_quote!(async unsafe fn f(&self);), Execution::Async, Safety::Unsafe)]
fn an_async_method_is_awaited_and_an_unsafe_one_called_in_an_unsafe_block(
    #[case] method: syn::TraitItemFn,
    #[case] execution: Execution,
    #[case] safety: Safety,
) {
    let shape = shape(method);
    assert_eq!((shape.execution, shape.safety), (execution, safety));
}

#[test]
fn self_passed_by_a_macro_as_a_type_is_the_whole_return_type() {
    let output = crate::test_support::through_a_macro(quote::quote!(Self));
    let method: syn::TraitItemFn = parse_quote!(fn f(&self) -> #output;);

    assert_eq!(
        shape(method),
        MethodShape::new(
            Receiver::Reference,
            SelfUse::Forwardable,
            SelfBound::Sized,
            ReturnShape::ItSelf,
            Execution::Sync,
            Safety::Safe,
        )
    );
}
