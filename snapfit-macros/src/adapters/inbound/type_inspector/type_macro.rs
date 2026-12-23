//! Adapter: the type macros written in a type, which hide the type they
//! write. Plays the role of its parent.

use syn::visit::Visit;

use super::quoted_path;

/// The first type macro written anywhere in `ty`, such as `request_type!`,
/// whose type snapfit cannot see. A group a `macro_rules!` puts around a
/// `$t:ty` is not one: its type is read as written.
pub(in crate::adapters::inbound) fn type_macro_in(ty: &syn::Type) -> Option<String> {
    let mut found = FirstTypeMacro(None);
    found.visit_type(ty);
    found.0
}

/// The name of the first type macro a visited type holds, with its `!`.
struct FirstTypeMacro(Option<String>);

impl<'ast> Visit<'ast> for FirstTypeMacro {
    fn visit_type_macro(&mut self, written: &'ast syn::TypeMacro) {
        let path = &written.mac.path;
        self.0
            .get_or_insert_with(|| format!("{}!", quoted_path(path)));
    }
}
