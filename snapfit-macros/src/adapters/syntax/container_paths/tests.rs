use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::*;

#[rstest]
#[case::plain(parse_quote!(#[container]), true)]
#[case::with_settings(parse_quote!(#[container(leaf_build = default)]), true)]
#[case::raw(parse_quote!(#[r#container]), true)]
#[case::through_snapfit(parse_quote!(#[snapfit::container(crate = snapfit)]), true)]
#[case::through_a_rooted_path(parse_quote!(#[::snapfit::container]), true)]
#[case::through_the_crate_setting(parse_quote!(#[di::container(crate = di)]), true)]
#[case::through_its_own_crate_setting(parse_quote!(#[via::di::container(crate = ::via::di)]), true)]
#[case::through_another_path_than_its_crate(parse_quote!(#[other::container(crate = via)]), false)]
#[case::through_a_raw_crate_setting(parse_quote!(#[r#di::container]), true)]
#[case::through_another_crate(parse_quote!(#[other::container]), false)]
#[case::through_a_longer_path(parse_quote!(#[my_app::snapfit::container]), false)]
#[case::another_word(parse_quote!(#[containers]), false)]
#[case::another_attribute_of_snapfit(parse_quote!(#[snapfit::static_dispatch]), false)]
fn a_container_attribute_is_read_plain_or_raw_or_through_the_path_to_snapfit(
    #[case] attr: syn::Attribute,
    #[case] expected: bool,
) {
    let paths = ContainerPaths::of(&quote!(crate = ::di), std::slice::from_ref(&attr));

    assert_eq!(paths.reach(&attr), expected);
}

#[rstest]
#[case::of_a_container_through_the_same_path(parse_quote!(#[di::container(crate = di)]), true)]
#[case::of_a_plain_container(parse_quote!(#[container(crate = di)]), true)]
#[case::quoted(parse_quote!(#[container(crate = "di")]), false)]
#[case::of_another_attribute(parse_quote!(#[wired(crate = di)]), false)]
fn a_container_attribute_is_read_through_the_crate_path_another_one_gives(
    #[case] other: syn::Attribute,
    #[case] expected: bool,
) {
    let paths = ContainerPaths::of(&quote!(), &[other]);

    assert_eq!(paths.reach(&parse_quote!(#[di::container])), expected);
}
