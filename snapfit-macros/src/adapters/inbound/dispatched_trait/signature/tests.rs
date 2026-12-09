use rstest::rstest;
use syn::parse_quote;

use super::*;

mod calls;

fn shape(method: syn::TraitItemFn) -> MethodShape {
    method_shape(&method.sig)
}

#[rstest]
#[case::none(parse_quote!(fn f();), Receiver::None)]
#[case::value(parse_quote!(fn f(self);), Receiver::Value)]
#[case::mutable_value(parse_quote!(fn f(mut self);), Receiver::Value)]
#[case::typed_value(parse_quote!(fn f(self: Self);), Receiver::Value)]
#[case::reference(parse_quote!(fn f(&self);), Receiver::Reference)]
#[case::named_mutable_reference(parse_quote!(fn f(&'a mut self);), Receiver::Reference)]
#[case::typed_reference(parse_quote!(fn f(self: &mut Self);), Receiver::Reference)]
#[case::boxed(parse_quote!(fn f(self: Box<Self>);), Receiver::Other)]
#[case::pinned(parse_quote!(fn f(self: Pin<&mut Self>);), Receiver::Other)]
fn each_receiver_is_read_as_its_kind(#[case] method: syn::TraitItemFn, #[case] receiver: Receiver) {
    assert_eq!(shape(method).receiver, receiver);
}

#[rstest]
#[case::whole_return(parse_quote!(fn f(&self) -> Self;), SelfUse::Forwardable)]
#[case::associated_path(parse_quote!(fn f(&self) -> Vec<Self::Row>;), SelfUse::Forwardable)]
#[case::qualified_path(parse_quote!(fn f(&self) -> <Self as Database>::Row;), SelfUse::Forwardable)]
#[case::where_bound(
    parse_quote!(
        fn f(self)
        where
            Self: Sized;
    ),
    SelfUse::Forwardable
)]
#[case::raw_where_bound(
    parse_quote!(
        fn f(self)
        where
            Self: r#Sized;
    ),
    SelfUse::Forwardable
)]
#[case::argument(parse_quote!(fn f(&self, other: Self);), SelfUse::Elsewhere)]
#[case::referenced_argument(parse_quote!(fn f(&self, other: &Self);), SelfUse::Elsewhere)]
#[case::inside_the_return_type(parse_quote!(fn f(&self) -> Option<Self>;), SelfUse::Elsewhere)]
#[case::generic_bound(parse_quote!(fn f<T: Into<Self>>(&self, t: T);), SelfUse::Elsewhere)]
#[case::where_bound_of_a_parameter(
    parse_quote!(
        fn f<T>(&self, t: T)
        where
            T: PartialEq<Self>;
    ),
    SelfUse::Elsewhere
)]
#[case::closure_argument(parse_quote!(fn f(&self, g: impl Fn(&Self));), SelfUse::Elsewhere)]
fn self_is_forwardable_only_as_receiver_whole_return_path_or_bound(
    #[case] method: syn::TraitItemFn,
    #[case] self_use: SelfUse,
) {
    assert_eq!(shape(method).self_use, self_use);
}

#[rstest]
#[case::nothing(parse_quote!(fn f(&self);), ReturnShape::Plain)]
#[case::associated_type(parse_quote!(fn f(&self) -> Self::Row;), ReturnShape::Plain)]
#[case::whole_self(parse_quote!(fn f(self) -> Self;), ReturnShape::ItSelf)]
#[case::impl_trait(parse_quote!(fn f(&self) -> impl Iterator<Item = u32>;), ReturnShape::ImplTrait)]
#[case::impl_trait_inside(parse_quote!(fn f(&self) -> Box<impl Display>;), ReturnShape::ImplTrait)]
fn a_return_is_read_as_self_as_impl_trait_or_plain(
    #[case] method: syn::TraitItemFn,
    #[case] returns: ReturnShape,
) {
    assert_eq!(shape(method).returns, returns);
}
