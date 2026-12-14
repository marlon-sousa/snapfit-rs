use proc_macro2::TokenStream;
use quote::quote;

use super::*;
use crate::adapters::inbound::test_support::places;
use crate::domain::ShapeProblem;

fn written_settings_of_the_container(
    tokens: TokenStream,
) -> Result<Written<NestedMeta>, ArgumentProblem> {
    written_settings(tokens, SettingList::Container)
}

fn written_places(tokens: TokenStream) -> Vec<Place> {
    places(&written_settings_of_the_container(tokens).unwrap().settings)
}

#[test]
fn settings_both_splitters_count_alike_are_at_their_positions() {
    assert_eq!(
        written_places(quote!(crate = di, parent = Shop, introspection)),
        [Place::at(0), Place::at(1), Place::at(2)]
    );
}

#[test]
fn settings_the_splitters_count_differently_are_at_the_attribute() {
    // darling reads `a < b` and `d > ::E` as two values; the splitter the
    // diagnostics use reads one type, `a<b, fallible = d>::E`.
    assert_eq!(
        written_places(quote!(deps = a < b, fallible = d > ::E)),
        [Place::Attribute, Place::Attribute]
    );
}

#[test]
fn an_unreadable_attribute_keeps_the_words_of_reading_it_whole() {
    let problem = written_settings_of_the_container(quote!(crate = di parent)).unwrap_err();
    assert_eq!(
        problem,
        ArgumentProblem::Unreadable("expected `,`".to_owned())
    );
}

#[test]
fn settings_beside_one_snapfit_names_are_each_read_at_their_position() {
    let written = written_settings_of_the_container(quote!(
        crate(di) = di,
        concurrent_build = true,
        parent = App
    ))
    .unwrap();

    assert_eq!(places(&written.settings), [Place::at(1), Place::at(2)]);
    assert_eq!(places(&written.refused), [Place::at(0)]);
    assert!(matches!(
        &written.refused[0].value,
        ArgumentProblem::Shape(shape) if matches!(**shape, ShapeProblem::EnclosedAndAssigned { .. })
    ));
}

#[rstest::rstest]
#[case::a_value_syn_cannot_read(quote!(crate(di) = di, concurrent_build = true false), "expected `,`")]
#[case::an_empty_setting_after_a_shape(quote!(crate(di) = di,,), "expected `,`")]
#[case::an_empty_setting_before_a_shape(quote!(,crate(di) = di), "expected identifier or literal")]
fn a_setting_snapfit_cannot_name_keeps_syns_words_for_the_whole_attribute(
    #[case] tokens: TokenStream,
    #[case] words: &str,
) {
    let problem = written_settings_of_the_container(tokens).unwrap_err();
    assert_eq!(problem, ArgumentProblem::Unreadable(words.to_owned()));
}

#[test]
fn a_shape_before_a_trailing_comma_is_refused_at_it() {
    let written = written_settings_of_the_container(quote!(crate(x) = y,)).unwrap();

    assert!(written.settings.is_empty());
    assert_eq!(places(&written.refused), [Place::at(0)]);
}

#[test]
fn every_setting_snapfit_names_is_refused_at_it() {
    let written = written_settings_of_the_container(quote!(
        crate(di) = di,
        parent[App] = App,
        field_defaults(leaf_build = default)
    ))
    .unwrap();

    assert_eq!(places(&written.settings), [Place::at(2)]);
    assert_eq!(places(&written.refused), [Place::at(0), Place::at(1)]);
}
