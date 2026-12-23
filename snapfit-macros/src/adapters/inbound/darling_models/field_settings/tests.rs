use quote::quote;
use rstest::rstest;

use super::*;
use crate::adapters::inbound::darling_models::Place;
use crate::adapters::inbound::test_support::places as places_of;
use crate::domain::{Lifecycle, UnknownSetting};

fn places(read: &FieldSettings) -> Vec<Place> {
    places_of(&read.settings)
}

#[test]
fn settings_after_a_generic_context_are_at_their_positions() {
    let read = FieldSettings::read(
        &quote!(
            context = HashMap<String, fn(u8) -> u8>,
            deps = [config],
            fallible = true
        ),
        SettingList::Field(Lifecycle::Singleton),
    )
    .unwrap();
    assert_eq!(read.contexts.len(), 1);
    assert_eq!(places(&read), [Place::at(1), Place::at(2)]);
}

#[test]
fn settings_the_splitters_count_differently_are_at_the_attribute() {
    // Read whole, `deps = a < b` and `fallible = d > ::E` are two settings;
    // the splitter the diagnostics use reads one type, `a<b, fallible = d>::E`.
    let read = FieldSettings::read(
        &quote!(deps = a < b, fallible = d > ::E, async, async),
        SettingList::Field(Lifecycle::Singleton),
    )
    .unwrap();
    assert_eq!(places(&read), [Place::Attribute; 4]);
}

#[test]
fn an_unreadable_field_attribute_keeps_the_words_of_reading_it_whole() {
    let Err(problem) = FieldSettings::read(
        &quote!(deps = [config] fallible),
        SettingList::Field(Lifecycle::Singleton),
    ) else {
        panic!("the attribute should not read");
    };
    assert_eq!(problem.to_string(), "expected `,`");
}

/// How many settings of each kind a read keeps.
#[derive(Debug, Default, PartialEq, Eq)]
struct Counts {
    implementations: usize,
    contexts: usize,
    errors: usize,
    others: usize,
}

impl From<&FieldSettings> for Counts {
    fn from(read: &FieldSettings) -> Self {
        Self {
            implementations: read.implementations.len(),
            contexts: read.contexts.len(),
            errors: read.errors.len(),
            others: read.settings.len(),
        }
    }
}

#[rstest]
#[case::implementation(
    quote!(implementation = Postgres),
    Counts { implementations: 1, ..Counts::default() }
)]
#[case::implementations(
    quote!(implementations = [Postgres, Mock]),
    Counts { implementations: 1, ..Counts::default() }
)]
#[case::context(quote!(context = Request), Counts { contexts: 1, ..Counts::default() })]
#[case::error(quote!(error = DbError), Counts { errors: 1, ..Counts::default() })]
#[case::each_once(
    quote!(implementation = Postgres, context = Request, error = DbError, deps = [config]),
    Counts { implementations: 1, contexts: 1, errors: 1, others: 1 }
)]
#[case::repeated(
    quote!(context = A, context = B, error = E, error = F),
    Counts { contexts: 2, errors: 2, ..Counts::default() }
)]
#[case::raw_words(
    quote!(r#implementation = Postgres, r#context = Request, r#error = DbError, r#deps = [config]),
    Counts { implementations: 1, contexts: 1, errors: 1, others: 1 }
)]
#[case::raw_implementations(
    quote!(r#implementations = [Postgres, Mock]),
    Counts { implementations: 1, ..Counts::default() }
)]
#[case::capitalised_word(quote!(Context = Request), Counts { others: 1, ..Counts::default() })]
#[case::longer_word(quote!(contexts = Request), Counts { others: 1, ..Counts::default() })]
fn each_setting_whose_value_is_a_type_is_taken_out_by_its_word(
    #[case] tokens: proc_macro2::TokenStream,
    #[case] expected: Counts,
) {
    let read = FieldSettings::read(&tokens, SettingList::Field(Lifecycle::Singleton)).unwrap();
    assert_eq!(Counts::from(&read), expected);
}

#[rstest]
#[case::implementation(quote!(implementation = Postgres), ImplementationKey::One)]
#[case::implementations(quote!(implementations = [Postgres]), ImplementationKey::Several)]
#[case::raw_implementation(quote!(r#implementation = Postgres), ImplementationKey::One)]
#[case::raw_implementations(quote!(r#implementations = [Postgres]), ImplementationKey::Several)]
fn an_implementation_setting_keeps_which_word_it_was_written_with(
    #[case] tokens: proc_macro2::TokenStream,
    #[case] key: ImplementationKey,
) {
    let read = FieldSettings::read(&tokens, SettingList::Field(Lifecycle::Singleton)).unwrap();
    let keys: Vec<_> = read.implementations.iter().map(|meta| meta.key).collect();
    assert_eq!(keys, [key]);
}

#[rstest]
#[case::implementation(quote!(implementation[Pg] = Pg, implementation = Pg), ArgumentProblem::RepeatedImplementation)]
#[case::implementations(quote!(implementations[Pg] = [Pg], implementations = [Pg]), ArgumentProblem::RepeatedImplementations)]
#[case::context(quote!(context[Config] = Config, context = Config), ArgumentProblem::RepeatedContext)]
#[case::error(quote!(error[E] = E, error = E), ArgumentProblem::RepeatedError)]
fn a_setting_whose_value_is_a_type_written_again_beside_a_shape_is_refused_at_the_attribute(
    #[case] tokens: proc_macro2::TokenStream,
    #[case] repeated: ArgumentProblem,
) {
    let read = FieldSettings::read(&tokens, SettingList::Field(Lifecycle::Singleton)).unwrap();
    assert_eq!(places_of(&read.refused), [Place::at(0), Place::Attribute]);
    assert_eq!(read.refused[1].value, repeated);
}

#[rstest]
#[case::on_a_transient(Lifecycle::Transient, TypeSettingWord::iter().collect())]
#[case::on_a_singleton(
    Lifecycle::Singleton,
    vec![TypeSettingWord::Implementation, TypeSettingWord::Implementations]
)]
fn every_setting_whose_value_is_a_type_is_offered_where_it_works(
    #[case] lifecycle: Lifecycle,
    #[case] expected: Vec<TypeSettingWord>,
) {
    let words = UnknownSetting::new("bogus", SettingList::Field(lifecycle))
        .to_string()
        .replace(',', "");
    let offered: Vec<TypeSettingWord> = words.split(' ').flat_map(str::parse).collect();
    assert_eq!(offered, expected);
}
