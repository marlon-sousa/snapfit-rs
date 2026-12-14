use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::super::*;

#[rstest]
#[case::a_comparison_in_a_const_block(quote!(Foo<{ 1 < 2 }>), "Foo<{ 1 < 2 }>")]
#[case::a_greater_than_in_a_const_block(quote!(Foo<{ 2 > 1 }>), "Foo<{ 2 > 1 }>")]
#[case::a_comparison_or_equal_in_a_const_block(quote!(Foo<{ 1 <= 2 }>), "Foo<{ 1 <= 2 }>")]
#[case::a_shift_as_an_array_length(quote!([u8; 1 << 2]), "[u8; 1 << 2]")]
#[case::a_shift_assignment_in_a_const_block(quote!(Foo<{ a >>= 1 }>), "Foo<{ a >>= 1 }>")]
#[case::a_left_shift_assignment_in_a_const_block(quote!(Foo<{ a <<= 1 }>), "Foo<{ a <<= 1 }>")]
#[case::a_product_as_an_array_length(quote!([u8; 2 * 2]), "[u8; 2 * 2]")]
#[case::a_bitwise_and_as_an_array_length(quote!([u8; 2 & 3]), "[u8; 2 & 3]")]
#[case::a_logical_and_in_a_const_block(quote!(Foo<{ a && b }>), "Foo<{ a && b }>")]
#[case::a_negative_length(quote!([u8; -N as usize]), "[u8; -N as usize]")]
#[case::a_negative_const_argument(quote!(Foo<-1>), "Foo<-1>")]
#[case::a_method_call_in_a_const_block(quote!(Foo<{ N.max(2) }>), "Foo<{ N.max(2) }>")]
#[case::a_turbofish_call_in_a_const_block(quote!(Foo<{ size_of::<u8>() }>), "Foo<{ size_of::<u8>() }>")]
#[case::a_qualified_path_at_the_start_of_a_length(quote!([u8; <<A as B>::C as D>::N]), "[u8; <<A as B>::C as D>::N]")]
#[case::a_compound_assignment(quote!([u8; { let mut n = 1; n += 1; n }]), "[u8; { let mut n = 1; n += 1; n }]")]
#[case::a_reference_after_if(quote!([u8; if &A == &B { 1 } else { 2 }]), "[u8; if &A == &B { 1 } else { 2 }]")]
#[case::a_dereference_after_match(quote!([u8; match *P { _ => 1 }]), "[u8; match *P { _ => 1 }]")]
#[case::a_negation_after_if(quote!([u8; if !A { 1 } else { 2 }]), "[u8; if !A { 1 } else { 2 }]")]
#[case::a_minus_after_if(quote!([u8; if -X > 0 { 1 } else { 2 }]), "[u8; if -X > 0 { 1 } else { 2 }]")]
#[case::a_block_after_a_group(quote!([u8; { if (A) { 1 } else { 2 } }]), "[u8; { if (A) { 1 } else { 2 } }]")]
#[case::a_cast_to_a_generic_type(quote!([u8; { x as Foo<u8> }]), "[u8; { x as Foo<u8> }]")]
#[case::an_operator_after_a_cast(quote!([u8; N as usize & 3]), "[u8; N as usize & 3]")]
#[case::a_label_and_a_break(quote!([u8; { 'a: loop { break 'a 1 } }]), "[u8; { 'a: loop { break 'a 1 } }]")]
#[case::an_inclusive_range_in_a_match(quote!([u8; { match N { 0..=2 => 1, _ => 2 } }]), "[u8; { match N { 0..=2 => 1, _ => 2 } }]")]
#[case::an_attribute_on_a_statement(quote!([u8; { #[allow(unused)] let x = 1; x }]), "[u8; { #[allow(unused)] let x = 1; x }]")]
#[case::a_question_mark_after_a_call(quote!(Foo<{ f()? }>), "Foo<{ f()? }>")]
#[case::a_range_after_an_equals_sign(quote!([u8; { let r = ..5; 1 }]), "[u8; { let r = ..5; 1 }]")]
#[case::a_struct_update(quote!(Foo<{ Foo { a: 1, ..X } }>), "Foo<{ Foo { a: 1, ..X } }>")]
#[case::a_closure(quote!([u8; { (|x: usize| x + 1)(1) }]), "[u8; { (|x: usize| x + 1)(1) }]")]
#[case::a_closure_with_no_parameters(quote!([u8; { (|| 1)() }]), "[u8; { (|| 1)() }]")]
#[case::a_closure_moving(quote!([u8; { (move || 1)() }]), "[u8; { (move || 1)() }]")]
#[case::a_logical_or(quote!(Foo<{ a || b }>), "Foo<{ a || b }>")]
#[case::a_bitwise_or(quote!(Foo<{ a | b }>), "Foo<{ a | b }>")]
#[case::an_attribute_after_a_block(quote!([u8; { if x {} #[allow(unused)] let y = 1; y }]), "[u8; { if x {} #[allow(unused)] let y = 1; y }]")]
#[case::a_comparison_after_a_cast(quote!([u8; { (x as i32 > f(a < b)) as usize }]), "[u8; { (x as i32 > f(a < b)) as usize }]")]
#[case::a_leading_bar_in_a_match_arm(quote!([u8; match 3 { | 1 => 2, _ => 3 }]), "[u8; match 3 { | 1 => 2, _ => 3 }]")]
#[case::alternatives_in_a_match_arm(quote!([u8; match N { 1 | 2 => 2, _ => 3 }]), "[u8; match N { 1 | 2 => 2, _ => 3 }]")]
fn an_expression_in_a_type_is_written_with_its_operators_spaced(
    #[case] tokens: TokenStream,
    #[case] written: &str,
) {
    assert_eq!(compact_type_tokens(tokens), written);
}

#[rstest]
#[case::colons_and_commas(quote!(Foo<{ f("x < y , z :: w : v") }>), r#"Foo<{ f("x < y , z :: w : v") }>"#)]
#[case::angle_brackets(quote!(Foo<{ g("< a >") }>), r#"Foo<{ g("< a >") }>"#)]
#[case::a_char(quote!(Foo<{ '<' }>), "Foo<{ '<' }>")]
#[case::a_byte_string(quote!(Foo<{ b"<a , b>" }>), r#"Foo<{ b"<a , b>" }>"#)]
fn a_literal_is_written_as_it_is(#[case] tokens: TokenStream, #[case] written: &str) {
    assert_eq!(compact_type_tokens(tokens), written);
}
