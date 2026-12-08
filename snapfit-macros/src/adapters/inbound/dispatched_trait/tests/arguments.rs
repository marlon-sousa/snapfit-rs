use quote::quote;
use syn::parse_quote;

use super::*;
use crate::domain::DispatchArguments;

#[test]
fn the_arguments_are_counted_by_kind() {
    let item: syn::Item = parse_quote!(
        trait Database {}
    );
    let cases = [
        (quote!(), DispatchArguments::new(0, 0, 0)),
        (
            quote!(remote = other::Store),
            DispatchArguments::new(1, 0, 0),
        ),
        (quote!(remote), DispatchArguments::new(0, 0, 1)),
        (quote!(inline), DispatchArguments::new(0, 0, 1)),
        (
            quote!(remote = other::Store<u32>),
            DispatchArguments::new(1, 0, 0),
        ),
        (
            quote!(remote = other::Store, inline),
            DispatchArguments::new(1, 0, 1),
        ),
        (quote!(crate = di), DispatchArguments::new(0, 1, 0)),
        (quote!(crate = ::shop::di,), DispatchArguments::new(0, 1, 0)),
        (
            quote!(crate = di, crate = di),
            DispatchArguments::new(0, 2, 0),
        ),
        (quote!(crate = "di"), DispatchArguments::new(0, 0, 1)),
        (quote!(crate = di, inline), DispatchArguments::new(0, 1, 1)),
        (quote!(crate), DispatchArguments::new(0, 0, 1)),
    ];
    for (args, arguments) in cases {
        let written = args.to_string();
        assert_eq!(read(args, item.clone()).arguments, arguments, "{written}");
    }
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
}
