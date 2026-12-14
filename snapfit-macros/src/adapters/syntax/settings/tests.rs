use proc_macro2::Group;
use quote::quote;
use rstest::rstest;

use super::*;

#[rstest]
#[case::none(quote!(), 0)]
#[case::one(quote!(crate = di), 1)]
#[case::trailing_comma(quote!(crate = di,), 1)]
#[case::generic_arguments(quote!(crate = di, remote = other::Store<u32>), 2)]
#[case::two_generic_arguments(quote!(remote = other::Store<u32, u64>, crate = di), 2)]
#[case::nested_generic_arguments(quote!(context = HashMap<String, Vec<u8>>, deps = [a]), 2)]
#[case::arrow_in_a_trait_object(quote!(context = Box<dyn Fn(u8) -> Vec<u8, A>>, deps = [a]), 2)]
#[case::fn_type_argument(quote!(remote = other::Store<u32, fn(u8) -> u8>, crate = di), 2)]
#[case::associated_type_binding(quote!(remote = S<T, Output = u8>, crate = di), 2)]
#[case::repeated_setting(quote!(error = Either<u8, fn(u8)>, deps = [a], deps = [a]), 3)]
#[case::unreadable_setting(quote!(leaf_build = what ever <, crate = di, parent(x)), 3)]
#[case::less_than(quote!(crate = a < b, remote = x), 2)]
#[case::less_than_then_a_word(quote!(crate = a < b, other), 2)]
#[case::comparison(quote!(fallible = 1 < 2, build = constructor(f)), 2)]
#[case::less_than_then_greater_than(quote!(crate = a < b, deps = c > d, async), 3)]
#[case::call_with_commas(quote!(build = builder(start = s, finish = f), deps = [a, b]), 2)]
#[case::empty_setting(quote!(crate = 3,, remote = x::Y), 3)]
#[case::empty_setting_then_a_trailing_comma(quote!(crate = di,,), 2)]
#[case::comma_alone(quote!(,), 1)]
#[case::brackets_then_a_generic_value(quote!(context[Config] = HashMap<u8, u8>, deps = [a]), 2)]
#[case::braces_then_a_value(quote!(crate{di} = di, deps = [a]), 2)]
#[case::brackets_then_nothing_then_another(quote!(deps[a] =, async = maybe), 2)]
fn the_settings_are_split_at_the_commas_between_them(
    #[case] args: TokenStream,
    #[case] count: usize,
) {
    assert_eq!(settings(&args).len(), count);
}

#[test]
fn a_setting_passed_whole_by_a_macro_is_taken_out_of_its_invisible_group() {
    let setting = quote!(crate = 3);
    let group = TokenTree::Group(Group::new(Delimiter::None, setting.clone()));
    let args: TokenStream = [group].into_iter().collect();
    assert_eq!(
        settings(&args)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        vec![setting.to_string()]
    );
}

#[test]
fn each_setting_keeps_its_tokens_as_written() {
    let args = quote!(remote = other::Store<u32, fn(u8) -> u8>, crate = a < b, deps = c > d);
    let written: Vec<String> = settings(&args).iter().map(ToString::to_string).collect();
    assert_eq!(
        written,
        [
            quote!(remote = other::Store<u32, fn(u8) -> u8>).to_string(),
            quote!(crate = a < b).to_string(),
            quote!(deps = c > d).to_string(),
        ]
    );
}

#[rstest]
#[case::a_group_holding_two_words(quote!((a b)), false)]
#[case::such_a_group_among_generic_arguments(quote!(Vec<(a b)>), false)]
#[case::a_type(quote!(Vec<(u8, u16)>), true)]
fn a_type_reads_to_its_end_only_when_every_group_in_it_reads(
    #[case] tokens: proc_macro2::TokenStream,
    #[case] reads: bool,
) {
    let read = (|input: ParseStream<'_>| {
        let reads = reads_to_its_end(input, type_value);
        input.parse::<proc_macro2::TokenStream>().map(|_| reads)
    })
    .parse2(tokens);
    assert_eq!(read.ok(), Some(reads));
}

#[rstest]
#[case::a_lifetime_after_a_type(quote!(Foo<u8, 'b>, rest), "Foo < u8 , 'b >")]
fn a_type_value_keeps_the_tokens_it_was_written_with(
    #[case] tokens: proc_macro2::TokenStream,
    #[case] written: &str,
) {
    let value = (|input: ParseStream<'_>| {
        let value = type_value(input);
        input.parse::<proc_macro2::TokenStream>().and(value)
    })
    .parse2(tokens);
    assert_eq!(
        value.map(|value| value.to_string()).ok().as_deref(),
        Some(written)
    );
}

#[test]
fn a_type_value_keeps_a_group_a_macro_passed() {
    let passed = Group::new(proc_macro2::Delimiter::None, quote!(u8));
    let value = (|input: ParseStream<'_>| type_value(input)).parse2(quote!(Vec<#passed>));
    let kept = value.ok().and_then(|value| value.into_iter().nth(2));
    assert!(
        matches!(&kept, Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::None),
        "{kept:?}"
    );
}

#[rstest]
#[case::none(quote!(), 0)]
#[case::one_type(quote!(Foo<u8, u16>), 1)]
#[case::a_type_and_a_comparison(quote!(Foo<u8, u16>, a < b), 2)]
#[case::a_comparison_and_a_type(quote!(a < b, Foo<u8>), 2)]
#[case::a_trailing_comma(quote!(a, b,), 2)]
#[case::an_entry_syn_cannot_read(quote!(a b <, c), 2)]
fn the_entries_are_split_at_the_commas_between_them(
    #[case] tokens: TokenStream,
    #[case] count: usize,
) {
    assert_eq!(entries(&tokens).len(), count);
}

#[rstest]
#[case::values_beside_a_type(quote!(Foo<u8>, |x| x), Some(2))]
#[case::two_comparisons(quote!(a < b, c > d), Some(2))]
#[case::an_empty_value(quote!(Foo<u8>,, |x| x), Some(3))]
#[case::types(quote!(Foo<u8>, u16), None)]
#[case::one_value(quote!(a < b), None)]
#[case::fields(quote!(a: u8, b: u16), None)]
#[case::nothing(quote!(), None)]
fn values_are_listed_only_when_they_are_no_list_of_types(
    #[case] tokens: TokenStream,
    #[case] count: Option<usize>,
) {
    assert_eq!(values_listed(&tokens).map(|values| values.len()), count);
}
