//! Tests: how a field's type, and the type its `implementation` names,
//! are written, as far as copies of them go.

use rstest::rstest;
use syn::parse_quote;

use super::parsed_field;
use crate::domain::{Implementation, TypeSpelling};

#[rstest]
#[case::its_own_type_written_out(
    parse_quote! { #[transient] session: Session },
    TypeSpelling::Written,
    None
)]
#[case::its_own_type_through_a_macro(
    parse_quote! { #[transient] session: session_type!() },
    TypeSpelling::ThroughMacro,
    None
)]
#[case::an_implementation_through_a_macro(
    parse_quote! { #[transient(implementation = remote!())] vault: Arc<dyn Vault> },
    TypeSpelling::Written,
    Some(TypeSpelling::ThroughMacro)
)]
#[case::an_implementation_written_out_for_a_type_through_a_macro(
    parse_quote! { #[transient(implementation = RemoteVault)] vault: vault_type!() },
    TypeSpelling::ThroughMacro,
    Some(TypeSpelling::Written)
)]
#[case::an_implementation_through_a_macro_for_an_impl_trait(
    parse_quote! { #[transient(implementation = remote!())] vault: Arc<impl Vault> },
    TypeSpelling::Unnameable,
    Some(TypeSpelling::ThroughMacro)
)]
fn the_field_s_type_and_its_implementation_are_each_read_for_a_type_macro(
    #[case] field: syn::Field,
    #[case] spelling: TypeSpelling,
    #[case] implementation_spelling: Option<TypeSpelling>,
) {
    let dependency = parsed_field(&field).unwrap();
    let named = match dependency.implementation {
        Implementation::Named { spelling, .. } => Some(spelling),
        Implementation::OfField | Implementation::Listed(_) => None,
    };
    assert_eq!(
        (dependency.spelling, named),
        (spelling, implementation_spelling)
    );
}
