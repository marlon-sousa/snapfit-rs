//! Tests: how a field's type, and the type its `implementation` names,
//! are written, as far as copies of them go.

use rstest::rstest;
use syn::parse_quote;

use super::parsed_field;
use crate::domain::TypeSpelling;

/// A field's type and the type its `implementation` names are each read
/// for a type macro on their own, and the type its call builds is written
/// as its implementation, when it names one.
#[rstest]
#[case::its_own_type_written_out(
    parse_quote! { #[transient] session: Session },
    TypeSpelling::Written,
    TypeSpelling::Written
)]
#[case::its_own_type_through_a_macro(
    parse_quote! { #[transient] session: session_type!() },
    TypeSpelling::ThroughMacro,
    TypeSpelling::ThroughMacro
)]
#[case::an_implementation_through_a_macro(
    parse_quote! { #[transient(implementation = remote!())] vault: Arc<dyn Vault> },
    TypeSpelling::Written,
    TypeSpelling::ThroughMacro
)]
#[case::an_implementation_written_out_for_a_type_through_a_macro(
    parse_quote! { #[transient(implementation = RemoteVault)] vault: vault_type!() },
    TypeSpelling::ThroughMacro,
    TypeSpelling::Written
)]
#[case::an_implementation_through_a_macro_for_an_impl_trait(
    parse_quote! { #[transient(implementation = remote!())] vault: Arc<impl Vault> },
    TypeSpelling::Unnameable,
    TypeSpelling::ThroughMacro
)]
fn the_field_s_type_and_its_implementation_are_read_for_a_type_macro_apart_and_the_built_type_is_the_implementation(
    #[case] field: syn::Field,
    #[case] spelling: TypeSpelling,
    #[case] built_spelling: TypeSpelling,
) {
    let dependency = parsed_field(&field).unwrap();
    assert_eq!(
        (
            dependency.spelling,
            dependency
                .implementation
                .built_spelling(dependency.spelling)
        ),
        (spelling, built_spelling)
    );
}
