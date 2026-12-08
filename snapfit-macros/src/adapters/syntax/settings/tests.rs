use proc_macro2::Group;
use quote::quote;

use super::*;

#[test]
fn the_settings_are_split_at_the_commas_between_them() {
    let cases = [
        (quote!(), 0),
        (quote!(crate = di), 1),
        (quote!(crate = di,), 1),
        (quote!(crate = di, remote = other::Store<u32>), 2),
        (quote!(remote = other::Store<u32, u64>, crate = di), 2),
        (quote!(context = HashMap<String, Vec<u8>>, deps = [a]), 2),
        (
            quote!(context = Box<dyn Fn(u8) -> Vec<u8, A>>, deps = [a]),
            2,
        ),
        (quote!(crate = di,,), 2),
        (quote!(,), 1),
    ];
    for (args, count) in cases {
        let given = args.to_string();
        assert_eq!(settings(&args).len(), count, "{given}");
    }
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
