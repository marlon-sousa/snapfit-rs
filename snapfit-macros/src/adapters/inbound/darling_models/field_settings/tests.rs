use quote::quote;

use super::*;
use crate::adapters::inbound::darling_models::Place;

fn places(read: &FieldSettings) -> Vec<Place> {
    read.settings.iter().map(place).collect()
}

fn place(setting: &WrittenSetting) -> Place {
    setting.place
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
    assert_eq!(places(&read), [Place::at(1), Place::at(2)]);
}

#[test]
fn settings_the_splitters_count_differently_are_at_the_attribute() {
    // Read whole, `deps = a < b` and `fallible = d > ::E` are two settings;
    // the splitter the diagnostics use reads one type, `a<b, fallible = d>::E`.
    let read =
        FieldSettings::read(&quote!(deps = a < b, fallible = d > ::E, async, async)).unwrap();
    assert_eq!(places(&read), [Place::Attribute; 4]);
}

#[test]
fn an_unreadable_field_attribute_keeps_the_words_of_reading_it_whole() {
    let Err(problem) = FieldSettings::read(&quote!(deps = [config] fallible)) else {
        panic!("the attribute should not read");
    };
    assert_eq!(problem.to_string(), "expected `,`");
}
