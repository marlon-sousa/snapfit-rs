//! Tests: a field read as the container reads it, for the field parser's
//! tests to check.

use super::super::parse_field;
use crate::adapters::syntax::FieldDeclaration;
use crate::domain::{Accepted, DomainErrors};

/// The field read with every setting it refuses as an error, as the
/// container reports them.
pub(in crate::adapters::inbound::field_parser) fn parsed_field(
    field: &syn::Field,
) -> Result<FieldDeclaration, DomainErrors> {
    parse_field(field).and_then(Accepted::finish)
}

/// Every problem the field reports, as the user reads it.
pub(in crate::adapters::inbound::field_parser) fn messages_of(field: &syn::Field) -> Vec<String> {
    parsed_field(field)
        .unwrap_err()
        .iter()
        .map(ToString::to_string)
        .collect()
}

pub(super) fn message(field: &syn::Field) -> String {
    let errors: Vec<_> = parsed_field(field).unwrap_err().into_iter().collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    errors[0].to_string()
}

/// `message` as the field `field` reports it.
pub(in crate::adapters::inbound::field_parser) fn about(field: &str, message: &str) -> String {
    format!("field '{field}': {message}")
}
