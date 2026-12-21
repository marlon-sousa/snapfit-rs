//! Tests: a transient whose type, or whose implementation, holds a type
//! macro, checked through the container's hidden function.

use syn::parse_quote;

use super::built;
use crate::adapters::outbound::expr::ValueSource;

/// Each check names the type through the container's hidden function, in
/// a branch that never runs, so that the macro is expanded once, in that
/// function's signature.
#[test]
fn a_transient_whose_type_holds_a_type_macro_is_left_unbound_and_checked_through_its_hidden_function()
 {
    let item: syn::ItemStruct = parse_quote! {
        struct App {
            #[transient]
            session: session_type!(),
            #[transient(deps = [session])]
            cart: Vec<cart_type!()>,
        }
    };

    assert_eq!(
        built(item, "cart", ValueSource::ContainerFields),
        "{let__snapfit_received_0={let__snapfit_unchecked=<session_type!()>::new();(||{let__snapfit_checked;iflet::core::option::Option::Some(__snapfit_never)=::core::option::Option::None{App::__snapfit_type_session(&__snapfit_never);__snapfit_checked=__snapfit_never;return__snapfit_checked;}(__snapfit_checked,)=(__snapfit_unchecked,);__snapfit_checked})()};{let__snapfit_unchecked=<Vec<cart_type!()>>::new(__snapfit_received_0);(||{let__snapfit_checked;iflet::core::option::Option::Some(__snapfit_never)=::core::option::Option::None{App::__snapfit_type_cart(&__snapfit_never);__snapfit_checked=__snapfit_never;return__snapfit_checked;}(__snapfit_checked,)=(__snapfit_unchecked,);__snapfit_checked})()}}"
    );
}

/// The check of an implementation written through a type macro names it
/// through the hidden function, and the value is then wrapped as before.
#[test]
fn a_transient_whose_implementation_is_a_type_macro_is_checked_through_its_hidden_function() {
    let item: syn::ItemStruct = parse_quote! {
        struct App {
            #[transient(implementation = remote!())]
            vault: Arc<dyn Vault>,
        }
    };

    assert_eq!(
        built(item, "vault", ValueSource::ContainerFields),
        "{let__snapfit_transient:Arc<dynVault>={let__snapfit_implementation=::std::sync::Arc::new({let__snapfit_unchecked=<remote!()>::new();(||{let__snapfit_checked;iflet::core::option::Option::Some(__snapfit_never)=::core::option::Option::None{App::__snapfit_type_vault(&__snapfit_never);__snapfit_checked=__snapfit_never;return__snapfit_checked;}(__snapfit_checked,)=(__snapfit_unchecked,);__snapfit_checked})()});__snapfit_implementation};__snapfit_transient}"
    );
}
