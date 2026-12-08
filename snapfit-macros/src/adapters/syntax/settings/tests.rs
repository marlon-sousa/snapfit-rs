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
        (
            quote!(remote = other::Store<u32, fn(u8) -> u8>, crate = di),
            2,
        ),
        (quote!(remote = S<T, Output = u8>, crate = di), 2),
        (
            quote!(error = Either<u8, fn(u8)>, deps = [a], deps = [a]),
            3,
        ),
        (quote!(leaf_build = what ever <, crate = di, mode(x)), 3),
        (quote!(crate = a < b, remote = x), 2),
        (quote!(crate = a < b, other), 2),
        (quote!(fallible = 1 < 2, build = constructor(f)), 2),
        (quote!(crate = a < b, deps = c > d, async), 3),
        (
            quote!(build = builder(start = s, finish = f), deps = [a, b]),
            2,
        ),
        (quote!(crate = 3,, remote = x::Y), 3),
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
