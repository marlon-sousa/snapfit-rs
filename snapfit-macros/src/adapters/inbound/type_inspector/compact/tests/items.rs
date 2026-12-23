use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::super::*;
use crate::test_support::through_a_macro;

#[rstest]
#[case::a_let_with_a_type(quote!([u8; { let x: Vec<u8> = v; 1 }]), "[u8; { let x: Vec<u8> = v; 1 }]")]
#[case::a_let_of_a_tuple_with_a_type(quote!([u8; { let (a, b): (Vec<u8>, u8) = v; a }]), "[u8; { let (a, b): (Vec<u8>, u8) = v; a }]")]
#[case::a_let_of_a_comparison(quote!([u8; { let b = a < c; 1 }]), "[u8; { let b = a < c; 1 }]")]
#[case::an_if_let(quote!([u8; { if let Some(x) = y { 1 } else { 2 } }]), "[u8; { if let Some(x) = y { 1 } else { 2 } }]")]
#[case::a_const_with_a_type(quote!([u8; { const N: Option<u8> = None; 1 }]), "[u8; { const N: Option<u8> = None; 1 }]")]
#[case::a_static_with_a_type(quote!([u8; { static S: Vec<u8> = Vec::new(); 1 }]), "[u8; { static S: Vec<u8> = Vec::new(); 1 }]")]
#[case::a_struct_with_fields(quote!([u8; { struct S { a: Vec<u8> } 1 }]), "[u8; { struct S { a: Vec<u8> } 1 }]")]
#[case::an_enum_with_variants(quote!([u8; { enum E { A(Vec<u8>), B { b: Vec<u8> } } 1 }]), "[u8; { enum E { A(Vec<u8>), B { b: Vec<u8> } } 1 }]")]
#[case::a_generic_function(quote!([u8; { fn f<T>(x: Vec<T>) -> Vec<T> { x } 1 }]), "[u8; { fn f<T>(x: Vec<T>) -> Vec<T> { x } 1 }]")]
#[case::a_const_function(quote!([u8; { const fn f() -> Option<u8> { None } 1 }]), "[u8; { const fn f() -> Option<u8> { None } 1 }]")]
#[case::a_generic_impl(quote!([u8; { impl<T> A for B<T> { fn f(&self) {} } 1 }]), "[u8; { impl<T> A for B<T> { fn f(&self) {} } 1 }]")]
#[case::a_trait_with_a_function(quote!([u8; { trait T { fn f(&self) -> Vec<u8>; } 1 }]), "[u8; { trait T { fn f(&self) -> Vec<u8>; } 1 }]")]
#[case::a_field_after_a_const_block(quote!([u8; { S { a: const { 1 }, b: c < d }; 1 }]), "[u8; { S { a: const { 1 }, b: c < d }; 1 }]")]
#[case::a_struct_pattern_with_a_type(quote!([u8; { let S { a, b }: S<u8> = s; 1 }]), "[u8; { let S { a, b }: S<u8> = s; 1 }]")]
#[case::a_cast_to_a_function_pointer(quote!([u8; { (f as fn() -> Vec<u8>)(); 1 }]), "[u8; { (f as fn() -> Vec<u8>)(); 1 }]")]
#[case::a_comparison_in_macro_input_after_an_arrow(quote!([u8; { m!(a -> b < c); 1 }]), "[u8; { m!(a -> b < c); 1 }]")]
#[case::the_never_type_before_a_body(quote!([u8; { fn f() -> ! { loop {} } 1 }]), "[u8; { fn f() -> ! { loop {} } 1 }]")]
#[case::a_type_alias(quote!([u8; { type A = Vec<u8>; 1 }]), "[u8; { type A = Vec<u8>; 1 }]")]
fn a_type_inside_a_value_is_written_as_a_type(#[case] tokens: TokenStream, #[case] written: &str) {
    assert_eq!(compact_type_tokens(tokens), written);
}

#[rstest]
#[case::as_an_arm_value(quote!([u8; match N { _ => |y: u8| y }]), "[u8; match N { _ => |y: u8| y }]")]
#[case::as_two_arm_values(quote!([u8; match N { 0 => |y: u8| y, _ => |z: u8| z }]), "[u8; match N { 0 => |y: u8| y, _ => |z: u8| z }]")]
#[case::after_alternatives(quote!([u8; match N { 1 | 2 => |y: u8| y, _ => g }]), "[u8; match N { 1 | 2 => |y: u8| y, _ => g }]")]
#[case::async_with_a_parameter(quote!([u8; { (async |x: u8| x)(1) }]), "[u8; { (async |x: u8| x)(1) }]")]
#[case::async_moving(quote!([u8; { (async move || 1)() }]), "[u8; { (async move || 1)() }]")]
#[case::with_a_return_type(quote!([u8; { (|x: u8| -> Vec<u8> { vec![x] })(1); 1 }]), "[u8; { (|x: u8| -> Vec<u8> { vec![x] })(1); 1 }]")]
#[case::an_async_block(quote!([u8; { async move { 1 } }]), "[u8; { async move { 1 } }]")]
fn a_closure_inside_a_value_is_written_as_a_closure(
    #[case] tokens: TokenStream,
    #[case] written: &str,
) {
    assert_eq!(compact_type_tokens(tokens), written);
}

#[rstest]
#[case::a_logical_and_between_comparisons(quote!(a < b && c > d), "a < b && c > d")]
#[case::a_greater_than(quote!(a > b), "a > b")]
#[case::a_closure(quote!(|x| x), "|x| x")]
#[case::a_question_mark_after_a_call(quote!(f()?), "f()?")]
#[case::a_question_mark_before_a_sum(quote!(x? + 1), "x? + 1")]
#[case::a_bitwise_or(quote!(a | b), "a | b")]
#[case::a_comparison_beside_a_type(quote!((Foo<u8>, a < b)), "(Foo<u8>, a < b)")]
#[case::a_comparison_beside_two_types(quote!((Foo<u8, u16>, a < b, Vec<u8>)), "(Foo<u8, u16>, a < b, Vec<u8>)")]
#[case::two_comparisons(quote!(a < b < c), "a < b < c")]
#[case::a_closure_beside_a_type(quote!((Foo<u8>, |x| x)), "(Foo<u8>, |x| x)")]
#[case::a_logical_and_beside_a_type(quote!((Foo<u8>, a < b && c)), "(Foo<u8>, a < b && c)")]
#[case::a_question_mark_beside_a_type(quote!((Foo<u8>, f()?)), "(Foo<u8>, f()?)")]
#[case::two_comparisons_in_a_tuple(quote!((a < b, c > d)), "(a < b, c > d)")]
#[case::a_comparison_and_a_greater_or_equal(quote!((a < b, c >= d)), "(a < b, c >= d)")]
#[case::values_in_square_brackets(quote!([Foo<u8>, |x| x]), "[Foo<u8>, |x| x]")]
#[case::a_logical_and_in_square_brackets(quote!([Foo<u8>, a < b && c]), "[Foo<u8>, a < b && c]")]
#[case::values_in_square_brackets_in_a_tuple(quote!(([Foo<u8>, |x| x], _)), "([Foo<u8>, |x| x], _)")]
#[case::comparisons_in_square_brackets(quote!([a < b, c > d]), "[a < b, c > d]")]
#[case::an_empty_value(quote!((Foo<u8>,, |x| x)), "(Foo<u8>,, |x| x)")]
#[case::two_trailing_commas_after_values(quote!((Foo<u8>, |x| x,,)), "(Foo<u8>, |x| x,,)")]
#[case::an_empty_first_value(quote!((, Foo<u8>, |x| x)), "(, Foo<u8>, |x| x)")]
#[case::a_trailing_comma_after_values(quote!((Foo<u8>, |x| x,)), "(Foo<u8>, |x| x,)")]
fn a_value_quoted_where_a_type_is_expected_is_written_as_a_value(
    #[case] tokens: TokenStream,
    #[case] written: &str,
) {
    assert_eq!(compact_type_tokens(tokens), written);
}

#[rstest]
#[case::settings_one_comparing(quote!(implementation = Foo<u8>, fallible = a < b), "implementation = Foo<u8>, fallible = a < b")]
#[case::a_comparison_after_a_type_in_brackets(quote!(context[Foo<u8>] = a < b), "context[Foo<u8>] = a < b")]
#[case::settings_one_after_a_type(quote!(fallible = a < b, implementation = Foo<u8, u16>), "fallible = a < b, implementation = Foo<u8, u16>")]
fn settings_to_write_are_each_written_on_their_own(
    #[case] tokens: TokenStream,
    #[case] written: &str,
) {
    assert_eq!(settings_to_write(&tokens), written);
}

#[rstest]
#[case::between_two_settings(quote!(a = 1,, b = 2), "a = 1, b = 2")]
#[case::several_in_a_row(quote!(a = 1,,,, b = 2), "a = 1, b = 2")]
#[case::before_the_first(quote!(, a = 1), "a = 1")]
#[case::after_the_last(quote!(a = 1,,), "a = 1")]
#[case::nothing_else(quote!(,,), "")]
#[case::in_a_list(quote!(deps = [, a,, b,,]), "deps = [a, b,]")]
#[case::in_a_call(quote!(build = builder(start = new,, finish = done)), "build = builder(start = new, finish = done)")]
#[case::in_a_list_in_a_list(quote!(deps = [parent(a,, b),, c]), "deps = [parent(a, b), c]")]
#[case::among_generic_arguments(quote!(implementation = Foo<u8,, u16>), "implementation = Foo<u8, u16>")]
#[case::in_a_macro_call_that_keeps_its_own(quote!(implementation = cache!(a,, b),, deps = []), "implementation = cache!(a,, b), deps = []")]
#[case::after_a_fragment_that_matched_nothing({ let nothing = through_a_macro(quote!()); quote!(#nothing, a = 1) }, "a = 1")]
#[case::in_a_list_a_macro_passed({ let list = through_a_macro(quote!([a,, b])); quote!(deps = #list) }, "deps = [a, b]")]
#[case::in_a_call_of_a_macro_a_macro_passed({ let path = through_a_macro(quote!(my::cache)); quote!(implementation = #path!(a,, b)) }, "implementation = my::cache!(a,, b)")]
#[case::in_a_call_of_a_macro_by_its_path_kept(quote!(implementation = my::cache!(a,, b)), "implementation = my::cache!(a,, b)")]
#[case::after_a_not_kept(quote!(fallible = !(a,, b)), "fallible = !(a,, b)")]
#[case::after_a_not_equal(quote!(fallible = a != (b,, c)), "fallible = a != (b, c)")]
#[case::in_an_attribute_kept(quote!(context = fn(#[my::attr(a,, b)] u8,, u8)), "context = fn(#[my::attr(a,, b)] u8, u8)")]
#[case::in_braces_kept(quote!(implementation = [N<{ m(a,, b) }>,, c]), "implementation = [N<{ m(a,, b) }>, c]")]
#[case::a_comma_after_a_comparison_kept(quote!(fallible = a <, deps = [b]), "fallible = a <, deps = [b]")]
#[case::a_comma_after_an_angle_bracket_kept(quote!(implementation = Foo<, u8>), "implementation = Foo <, u8 >")]
fn empty_entries_are_left_out_of_the_settings_to_write(
    #[case] tokens: TokenStream,
    #[case] written: &str,
) {
    assert_eq!(settings_to_write(&tokens), written);
}

#[rstest]
#[case::a_type_beside_a_comparison(quote!(Foo<u8, u16>, a < b), "Foo<u8, u16>, a < b")]
#[case::a_comparison_beside_a_type(quote!(a < b, Foo<u8>), "a < b, Foo<u8>")]
#[case::an_empty_entry(quote!(a,, b), "a,, b")]
fn entries_are_quoted_each_on_its_own(#[case] tokens: TokenStream, #[case] written: &str) {
    assert_eq!(quoted_entries(&tokens), written);
}

#[rstest]
#[case::beside_a_comparison(|passed| quote!((#passed, a < b)), "(Foo<u8, u16>, a < b)")]
#[case::beside_a_closure_in_square_brackets(|passed| quote!([#passed, |x| x]), "[Foo<u8, u16>, |x| x]")]
#[case::before_an_empty_value(|passed| quote!((#passed,, |x| x)), "(Foo<u8, u16>,, |x| x)")]
fn a_type_a_macro_passed_keeps_its_generic_arguments(
    #[case] around: fn(proc_macro2::Group) -> TokenStream,
    #[case] written: &str,
) {
    let passed = proc_macro2::Group::new(proc_macro2::Delimiter::None, quote!(Foo<u8, u16>));
    assert_eq!(compact_type_tokens(around(passed)), written);
}
