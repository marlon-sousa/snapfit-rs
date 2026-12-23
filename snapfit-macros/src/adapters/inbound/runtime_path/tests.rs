use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use rstest::rstest;

use super::*;
use crate::adapters::inbound::darling_models::ContainerAttrMeta;
use crate::test_support::through_a_macro;

fn written(path: syn::Path) -> String {
    path.to_token_stream().to_string()
}

#[rstest]
#[case::no_settings(quote!())]
#[case::other_setting(quote!(introspection = false))]
#[case::quoted_crate(quote!(crate = "di"))]
fn without_a_crate_setting_the_runtime_is_reached_through_snapfit(#[case] args: TokenStream) {
    assert_eq!(written(readable_runtime_path(&args)), ":: snapfit");
}

#[rstest]
#[case::alone(quote!(crate = di))]
#[case::trailing_comma(quote!(crate = di,))]
#[case::after_an_empty_setting(quote!(parent = , crate = di))]
#[case::after_an_unreadable_setting(quote!(leaf_build = what ever <, crate = di))]
#[case::given_twice(quote!(crate = di, crate = other))]
fn the_crate_setting_is_read_whatever_else_is_wrong_with_the_arguments(#[case] args: TokenStream) {
    assert_eq!(written(readable_runtime_path(&args)), "di");
}

#[rstest]
#[case::from_the_root(quote!(crate = ::shop::di), ":: shop :: di")]
#[case::from_the_crate(quote!(crate = crate::di), "crate :: di")]
#[case::through_a_macro({
    let passed = through_a_macro(quote!(::shop::di));
    quote!(crate = #passed)
}, ":: shop :: di")]
fn the_crate_setting_takes_a_path_from_the_root_or_through_a_macro(
    #[case] args: TokenStream,
    #[case] path: &str,
) {
    assert_eq!(written(readable_runtime_path(&args)), path);
}

#[rstest]
#[case::bare(quote!(crate))]
#[case::no_value(quote!(crate =))]
#[case::quoted(quote!(crate = "di"))]
#[case::call(quote!(crate = di::<u32>()))]
#[case::generic_arguments(quote!(crate = di::<u32>))]
#[case::generic_arguments_inside(quote!(crate = ::shop<u32>::di))]
#[case::another_setting(quote!(remote = di))]
fn a_crate_setting_that_is_no_path_gives_none(#[case] setting: TokenStream) {
    assert!(crate_path(&setting).is_none());
}

#[test]
fn a_crate_with_no_value_is_refused_as_needing_one() {
    assert_eq!(
        runtime_path(Some(Enclosable::Value(RuntimeMeta::Bare)))
            .unwrap_err()
            .to_string(),
        "the setting 'crate' needs a value, such as crate = snapfit"
    );
}

#[rstest]
#[case::path_in_parentheses(quote!(crate(di)), "parentheses", "crate = di")]
#[case::long_path_in_square_brackets(
    quote!(crate[::shop::di]),
    "square brackets",
    "crate = ::shop::di"
)]
#[case::empty_braces(quote!(crate{}), "braces", "it after an equals sign, such as crate = snapfit")]
#[case::raw_path(quote!(crate(r#snapfit)), "parentheses", "crate = r#snapfit")]
#[case::quoted(quote!(crate("di")), "parentheses", "it after an equals sign, such as crate = snapfit")]
#[case::two_paths(quote!(crate(di, snapfit)), "parentheses", "it after an equals sign, such as crate = snapfit")]
fn a_crate_in_brackets_is_told_to_write_its_path_after_an_equals_sign(
    #[case] args: TokenStream,
    #[case] brackets: &str,
    #[case] write: &str,
) {
    let meta = ContainerAttrMeta::from_tokens(args).unwrap();
    assert_eq!(
        runtime_path(meta.settings.runtime).unwrap_err().to_string(),
        format!(
            "crate takes the path snapfit is reached through after '=', not in {brackets}; write {write}"
        )
    );
}
