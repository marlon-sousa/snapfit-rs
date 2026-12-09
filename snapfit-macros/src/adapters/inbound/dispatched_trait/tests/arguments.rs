use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::domain::{
    DispatchArguments, DispatchSetting,
    DispatchSetting::{Other, Remote, Runtime},
    RuntimeValue,
};
use crate::test_support::through_a_macro;

#[rstest]
#[case::none(quote!(), vec![])]
#[case::remote(quote!(remote = other::Store), vec![Remote])]
#[case::raw_remote(quote!(r#remote = other::Store), vec![Remote])]
#[case::bare_remote(quote!(remote), vec![Other])]
#[case::unknown_word(quote!(inline), vec![Other])]
#[case::generic_remote(quote!(remote = other::Store<u32>), vec![Remote])]
#[case::remote_and_unknown(quote!(remote = other::Store, inline), vec![Remote, Other])]
#[case::crate_path(quote!(crate = di), vec![Runtime(RuntimeValue::Path)])]
#[case::crate_absolute_path(quote!(crate = ::shop::di,), vec![Runtime(RuntimeValue::Path)])]
#[case::crate_twice(quote!(crate = di, crate = di), vec![Runtime(RuntimeValue::Path), Runtime(RuntimeValue::Path)])]
#[case::quoted_crate(quote!(crate = "di"), vec![Runtime(RuntimeValue::Quoted("di".to_owned()))])]
#[case::number_crate(quote!(crate = 3), vec![Runtime(RuntimeValue::NotAPath("3".to_owned()))])]
#[case::generic_crate(quote!(crate = di::<u32>), vec![Runtime(RuntimeValue::NotAPath("di::<u32>".to_owned()))])]
#[case::crate_and_unknown(quote!(crate = di, inline), vec![Runtime(RuntimeValue::Path), Other])]
#[case::bare_crate(quote!(crate), vec![Runtime(RuntimeValue::Bare)])]
#[case::crate_without_value(quote!(crate =), vec![Other])]
#[case::empty_setting(quote!(crate = di,, inline), vec![Runtime(RuntimeValue::Path), Other, Other])]
#[case::remote_through_a_macro(through_a_macro(quote!(remote = other::Store)), vec![Remote])]
#[case::crate_through_a_macro(through_a_macro(quote!(crate = "di")), vec![Runtime(RuntimeValue::Quoted("di".to_owned()))])]
#[case::bare_remote_through_a_macro(through_a_macro(quote!(remote)), vec![Other])]
fn each_setting_is_read_in_the_order_written(
    #[case] args: TokenStream,
    #[case] settings: Vec<DispatchSetting>,
) {
    let item: syn::Item = parse_quote!(
        trait Database {}
    );
    let arguments = DispatchArguments::new(settings);
    assert_eq!(read(args, item).arguments, arguments);
}

#[test]
fn the_crate_setting_names_the_path_the_impls_reach_snapfit_through() {
    let runtime = |args| {
        trait_of(read(
            args,
            parse_quote!(
                trait Database {}
            ),
        ))
        .syntax
        .runtime
    };

    assert_eq!(runtime(quote!()), parse_quote!(::snapfit));
    assert_eq!(runtime(quote!(crate = di)), parse_quote!(di));
    assert_eq!(
        runtime(quote!(crate = ::shop::di)),
        parse_quote!(::shop::di)
    );
    assert_eq!(
        runtime(quote!(crate = "x", remote = a::B, crate = di)),
        parse_quote!(di)
    );
}
