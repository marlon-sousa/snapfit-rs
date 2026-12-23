//! Tests: the container's hidden function for each field whose built type
//! holds a type macro.

use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::pretty;

/// A transient whose type is a type macro, one that holds one inside
/// another type, one whose `Arc` holds one, one whose implementation is
/// one, and a raw name each get a function; a singleton, a transient
/// written out, a factory's and a `Default`'s get none.
#[test]
fn each_transient_whose_built_type_holds_a_type_macro_gets_a_hidden_function() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient]
            session: session_type!(),
            #[transient]
            wrapped: Wrapper<session_type!()>,
            #[transient]
            shared: Arc<session_type!()>,
            #[transient(implementation = remote!())]
            vault: Arc<dyn Vault>,
            #[transient]
            r#type: kind_type!(),
            #[singleton]
            config: config_type!(),
            #[transient]
            cart: Cart,
            #[transient(build = factory)]
            made: made_type!(),
            #[transient(build = default)]
            plain: plain_type!(),
        }
    });

    insta::assert_snapshot!(pretty(emit_hidden_functions(&plan)));
}

#[test]
fn a_container_with_no_type_macro_gets_no_hidden_function() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient]
            session: Session,
            #[transient(implementation = RemoteVault)]
            vault: Arc<dyn Vault>,
        }
    });

    assert!(emit_hidden_functions(&plan).is_empty());
}

/// The function is written on the hidden alias of a deprecated container,
/// whose use does not warn.
#[test]
fn a_deprecated_container_gets_its_hidden_functions_on_its_alias() {
    let plan = plan_for(parse_quote! {
        #[deprecated]
        struct App {
            #[transient]
            session: session_type!(),
        }
    });

    insta::assert_snapshot!(pretty(emit_hidden_functions(&plan)));
}
