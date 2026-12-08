use quote::quote;

use super::*;
use crate::adapters::inbound::darling_models::Place;
use crate::domain::SettingPosition;

fn places(tokens: TokenStream) -> Vec<Place> {
    let read = FieldSettings::read(&tokens).unwrap();
    read.settings.iter().map(|setting| setting.place).collect()
}

fn at(index: usize) -> Place {
    Place::Setting(SettingPosition::new(index))
}

#[test]
fn settings_after_a_generic_context_are_at_their_positions() {
    let read = FieldSettings::read(&quote!(
        context = HashMap<String, fn(u8) -> u8>,
        deps = [config],
        fallible = true
    ))
    .unwrap();
    assert_eq!(read.contexts.len(), 1);
    let places: Vec<Place> = read.settings.iter().map(|setting| setting.place).collect();
    assert_eq!(places, [at(1), at(2)]);
}

#[test]
fn settings_the_splitters_count_differently_are_at_the_attribute() {
    // Read whole, `deps = a < b` and `fallible = d > ::E` are two settings;
    // the splitter the diagnostics use reads one type, `a<b, fallible = d>::E`.
    assert_eq!(
        places(quote!(deps = a < b, fallible = d > ::E, async, async)),
        [Place::Attribute; 4]
    );
}

#[test]
fn an_unreadable_field_attribute_keeps_the_words_of_reading_it_whole() {
    let Err(problem) = FieldSettings::read(&quote!(deps = [config] fallible)) else {
        panic!("the attribute should not read");
    };
    assert_eq!(problem.to_string(), "expected `,`");
}
