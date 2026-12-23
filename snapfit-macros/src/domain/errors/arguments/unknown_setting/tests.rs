use rstest::rstest;

use super::*;

const SINGLETON: SettingList = SettingList::Field(Lifecycle::Singleton);
const TRANSIENT: SettingList = SettingList::Field(Lifecycle::Transient);

#[rstest]
#[case::on_the_container(
    SettingList::Container,
    "the container has no setting 'bogus'; its settings are crate, concurrent_build and field_defaults"
)]
#[case::in_field_defaults(
    SettingList::FieldDefaults,
    "field_defaults has no setting 'bogus'; its settings are leaf_build, async and fallible"
)]
#[case::on_a_singleton(
    SINGLETON,
    "#[singleton] has no setting 'bogus'; its settings are deps, build, implementation, implementations, async and fallible"
)]
#[case::on_a_transient(
    TRANSIENT,
    "#[transient] has no setting 'bogus'; its settings are deps, build, implementation, implementations, async, fallible, context and error"
)]
fn a_name_like_no_setting_is_told_every_setting_that_works_there(
    #[case] list: SettingList,
    #[case] expected: &str,
) {
    assert_eq!(UnknownSetting::new("bogus", list).to_string(), expected);
}

#[rstest]
#[case::a_setting_of_a_field("bulid", SINGLETON, "build")]
#[case::the_closest_of_two_alike("implementatons", SINGLETON, "implementations")]
#[case::the_other_of_two_alike("implementaton", SINGLETON, "implementation")]
#[case::a_setting_only_a_transient_has("contxt", TRANSIENT, "context")]
#[case::a_setting_of_two_words("concurent_build", SettingList::Container, "concurrent_build")]
#[case::a_setting_of_field_defaults("falible", SettingList::FieldDefaults, "fallible")]
fn a_misspelt_name_is_offered_the_closest_setting(
    #[case] name: &str,
    #[case] list: SettingList,
    #[case] closest: &str,
) {
    let words = UnknownSetting::new(name, list).to_string();
    assert!(
        words.ends_with(&format!("no setting '{name}'; did you mean {closest}?")),
        "{words}"
    );
}

#[rstest]
#[case::a_context_on_a_singleton("contxt", SINGLETON)]
#[case::an_error_on_a_singleton("eror", SINGLETON)]
#[case::a_planned_parent("parrent", SettingList::Container)]
#[case::a_planned_introspection("introspecton", SettingList::Container)]
fn a_misspelt_name_is_never_offered_a_setting_that_does_not_work_there(
    #[case] name: &str,
    #[case] list: SettingList,
) {
    let words = UnknownSetting::new(name, list).to_string();
    assert!(words.contains("; its settings are "), "{words}");
}
