use quote::quote;
use rstest::rstest;

use super::*;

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
