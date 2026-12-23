use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::domain::{DeclarationProblem, LifecyclePosition, SettingPosition};
use crate::test_support::pretty;

fn item() -> syn::ItemStruct {
    parse_quote! {
        #[derive(Debug)]
        #[container]
        #[snapfit::container(crate = snapfit)]
        #[di::container(crate = di)]
        #[other::container]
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

    let tokens = origins.compile_errors(&errors);

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn the_fallback_struct_is_the_item_without_snapfit_attributes() {
    let item = item();
    let containers = ContainerPaths::of(&TokenStream::new(), &item.attrs);

    insta::assert_snapshot!(pretty(fallback_struct(&item, &containers)));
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

#[rstest]
#[case::a_setting_of_the_second(1, Some(1), Some("fallible = maybe"))]
#[case::the_whole_second(1, None, Some("transient (build = default , fallible = maybe)"))]
#[case::the_first_past_its_cfg_attr(0, None, Some("singleton"))]
#[case::past_the_last_attribute(2, None, None)]
#[case::past_the_last_setting(1, Some(2), None)]
fn a_place_in_a_lifecycle_attribute_finds_that_attribute_among_the_field_s(
    #[case] attribute: usize,
    #[case] setting: Option<usize>,
    #[case] expected: Option<&str>,
) {
    let item: syn::ItemStruct = parse_quote! {
        pub struct App {
            #[cfg_attr(test, singleton)]
            #[singleton]
            #[transient(build = default, fallible = maybe)]
            config: Config,
        }
    };
    let origins = Origins::new(&quote!(), &item);
    let place = SettingPlace::Lifecycle {
        attribute: LifecyclePosition(attribute),
        setting: setting.map(SettingPosition::new),
    };

    let found = origins
        .setting_at(origins.fields.first(), place)
        .map(|tokens| tokens.to_string());

    assert_eq!(found.as_deref(), expected);
}
