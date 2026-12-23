//! Tests: several settings that take types, written with brackets right
//! after their word, are each read as they would be after `=`, and each
//! refused in its own words, beside the others.

use syn::parse_quote;

use super::messages_of;

#[test]
fn each_setting_s_contents_are_refused_after_its_brackets_beside_the_others() {
    let field: syn::Field = parse_quote!(
        #[transient(context{impl Fn()}, fallible = true, error["io"])]
        report: Report
    );
    assert_eq!(
        messages_of(&field),
        [
            "field 'report': 'context{impl Fn()}' writes its type in braces; write its type after an equals sign, such as context = &ReportRequest",
            "field 'report': 'impl Fn()' is not a type the container can name; write the type in full, such as context = &ReportRequest",
            "field 'report': 'error[\"io\"]' writes its type in square brackets; write its type after an equals sign, such as error = OpenFailed",
            "field 'report': error takes a type, not a string; write it unquoted: error = io",
        ]
    );
}
