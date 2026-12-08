use quote::quote;

use super::*;

fn places(tokens: TokenStream) -> Vec<Place> {
    let written = written_settings(tokens).unwrap();
    written.iter().map(|setting| setting.place).collect()
}

fn at(index: usize) -> Place {
    Place::Setting(SettingPosition::new(index))
}

#[test]
fn settings_both_splitters_count_alike_are_at_their_positions() {
    assert_eq!(
        places(quote!(crate = di, mode = "sync", parent)),
        [at(0), at(1), at(2)]
    );
}

#[test]
fn settings_the_splitters_count_differently_are_at_the_attribute() {
    // darling reads `a < b` and `d > ::E` as two values; the splitter the
    // diagnostics use reads one type, `a<b, fallible = d>::E`.
    assert_eq!(
        places(quote!(deps = a < b, fallible = d > ::E)),
        [Place::Attribute, Place::Attribute]
    );
}

#[test]
fn an_unreadable_attribute_keeps_the_words_of_reading_it_whole() {
    let problem = written_settings(quote!(crate = di mode)).unwrap_err();
    assert_eq!(
        problem,
        ArgumentProblem::Unreadable("expected `,`".to_owned())
    );
}
