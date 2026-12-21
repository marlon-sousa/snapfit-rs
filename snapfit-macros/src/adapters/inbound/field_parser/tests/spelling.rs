use rstest::rstest;
use syn::parse_quote;

use super::parsed_field;
use crate::domain::TypeSpelling;

/// The type a field's call builds is the one its `implementation` names,
/// when it names one, and else its own, so that each is read for a type
/// macro on its own.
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
fn the_built_type_is_read_from_the_implementation_when_the_field_names_one(
    #[case] field: syn::Field,
    #[case] spelling: TypeSpelling,
    #[case] built_spelling: TypeSpelling,
) {
    let dependency = parsed_field(&field).unwrap();
    assert_eq!(
        (dependency.spelling, dependency.built_spelling),
        (spelling, built_spelling)
    );
}
