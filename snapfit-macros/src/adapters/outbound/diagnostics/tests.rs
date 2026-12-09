use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::domain::{DeclarationProblem, SettingPosition};

fn item() -> syn::ItemStruct {
    parse_quote! {
        #[derive(Debug)]
        #[static_dispatch_for(Store as Stores)]
        #[extend_static_dispatch(Stores, [Mock])]
        pub struct App {
            /// Settings.
            #[singleton(deps = [missing])]
            pub config: Config,
            plain: Plain,
        }
    }
}

#[test]
fn every_error_becomes_one_compile_error_in_order() {
    let item = item();
    let origins = Origins::new(&quote!(), &item);
    let first = DomainError::Declaration(DeclarationProblem::TupleStruct);
    let second = DomainError::Declaration(DeclarationProblem::MultipleContainerAttributes);
    let errors = DomainErrors::check(vec![first, second]).unwrap_err();

    let text = origins.compile_errors(&errors).to_string();

    assert_eq!(text.matches("compile_error").count(), 2);
    assert!(text.find("tuple structs") < text.find("multiple #[container]"));
}

#[test]
fn the_fallback_struct_is_the_item_without_snapfit_attributes() {
    let fallback = fallback_struct(&item()).to_string();

    let expected = quote! {
        #[derive(Debug)]
        pub struct App {
            #[doc = r" Settings."]
            pub config: Config,
            plain: Plain,
        }
    };
    assert_eq!(fallback, expected.to_string());
}

#[rstest]
#[case::inside_the_second_setting(Some(1), 1, Some("async = maybe"))]
#[case::an_outer_setting_that_is_no_list(Some(0), 0, None)]
#[case::past_the_last_inner_setting(Some(1), 2, None)]
#[case::with_no_outer_setting(None, 0, None)]
fn a_place_inside_field_defaults_finds_the_setting_written_there_and_nothing_else(
    #[case] outer: Option<usize>,
    #[case] inner: usize,
    #[case] expected: Option<&str>,
) {
    let args = quote!(crate = ::snapfit, field_defaults(leaf_build = default, async = maybe));
    let origins = Origins::new(&args, &item());
    let place = SettingPlace::FieldDefaults {
        outer: outer.map(SettingPosition::new),
        inner: SettingPosition::new(inner),
    };

    let setting = origins
        .setting_at(None, place)
        .map(|tokens| tokens.to_string());

    assert_eq!(setting.as_deref(), expected);
}
