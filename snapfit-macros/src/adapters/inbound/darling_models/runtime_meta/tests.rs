use rstest::rstest;
use syn::parse_quote;

use super::*;

#[rstest]
#[case::one_module(parse_quote!(di))]
#[case::absolute(parse_quote!(::shop::di))]
#[case::from_the_crate(parse_quote!(crate::di))]
fn a_path_of_modules_is_read_as_the_path_to_snapfit(#[case] path: syn::Expr) {
    assert!(matches!(
        RuntimeMeta::from_expr(&path),
        Ok(RuntimeMeta::Path(_))
    ));
}

#[rstest]
#[case::string(parse_quote!("di"), RuntimeMeta::Quoted("di".to_owned()))]
#[case::number(parse_quote!(3), RuntimeMeta::Other("3".to_owned()))]
#[case::generic_arguments(parse_quote!(di::<u32>), RuntimeMeta::Other("di::<u32>".to_owned()))]
#[case::qualified_self(parse_quote!(<di>::x), RuntimeMeta::Other("<di>::x".to_owned()))]
fn a_string_or_anything_but_a_path_of_modules_is_kept_as_written(
    #[case] value: syn::Expr,
    #[case] meta: RuntimeMeta,
) {
    assert_eq!(RuntimeMeta::from_expr(&value).ok(), Some(meta));
}
