use quote::format_ident;
use rstest::rstest;
use syn::parse_quote;

use super::*;

fn read(settings: &[syn::Expr]) -> Result<(BuilderMethods, BuilderSyntax), DomainError> {
    methods(
        &DependencyName::new("exporter").unwrap(),
        &format_ident!("builder"),
        settings,
    )
}

fn names(methods: &BuilderMethods) -> (&str, &str) {
    (methods.start.as_str(), methods.finish.as_str())
}

#[test]
fn a_builder_without_settings_starts_with_builder_and_finishes_with_build() {
    let (methods, syntax) = read(&[]).unwrap();

    assert_eq!(names(&methods), ("builder", "build"));
    assert_eq!(syntax.start, format_ident!("builder"));
    assert_eq!(syntax.finish, format_ident!("build"));
}

#[rstest]
#[case::start(vec![parse_quote!(start = make)], "make", "build")]
#[case::finish(vec![parse_quote!(finish = done)], "builder", "done")]
#[case::both(vec![parse_quote!(finish = done), parse_quote!(start = make)], "make", "done")]
#[case::raw_keys(vec![parse_quote!(r#start = make), parse_quote!(r#finish = done)], "make", "done")]
fn start_and_finish_each_replace_their_default_alone_or_together(
    #[case] settings: Vec<syn::Expr>,
    #[case] start: &str,
    #[case] finish: &str,
) {
    let (methods, syntax) = read(&settings).unwrap();
    assert_eq!(names(&methods), (start, finish));
    assert_eq!(syntax.start, start);
    assert_eq!(syntax.finish, finish);
}

#[test]
fn every_setting_that_cannot_be_read_is_refused_in_one_error() {
    let settings: [syn::Expr; 4] = [
        parse_quote!(start = make),
        parse_quote!(begin = make),
        parse_quote!(finish = "done"),
        parse_quote!(start = again),
    ];

    assert_eq!(
        read(&settings).unwrap_err().to_string(),
        "builder(begin = make, finish = \"done\", start = again) on field 'exporter' cannot be read; builder takes start and finish, each with a function's name, such as builder(start = new_builder, finish = done)"
    );
}

#[test]
fn a_refused_setting_names_builder_s_keys_plain_and_the_user_s_own_as_written() {
    let settings: [syn::Expr; 3] = [
        parse_quote!(r#start = make),
        parse_quote!(r#strat = make),
        parse_quote!(r#start = again),
    ];

    assert_eq!(
        read(&settings).unwrap_err().to_string(),
        "builder(r#strat = make, start = again) on field 'exporter' cannot be read; builder takes start and finish, each with a function's name, such as builder(start = new_builder, finish = done)"
    );
}
