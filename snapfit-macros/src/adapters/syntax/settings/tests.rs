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
