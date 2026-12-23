use syn::parse_quote;

use super::test_support::plan_for;
use super::*;
use crate::test_support::pretty;

#[test]
fn a_container_is_emitted_as_a_struct_and_its_impls_that_parse() {
    let plan = plan_for(parse_quote! {
        #[derive(Clone)]
        pub struct AppContainer {
            #[singleton]
            config: Arc<Config>,
            #[singleton(deps = [config])]
            db: Arc<Database>,
            #[transient(deps = [config, db])]
            user_controller: UserController,
        }
    });

    let tokens = emit_container(&plan);
    let file: syn::File = syn::parse2(tokens).expect("emitted tokens must be valid Rust");

    // struct, its Stored, the const naming its new, inherent new, Default, Container, getters, and the
    // provider of user_controller with its Clone, its Debug and its get
    assert_eq!(file.items.len(), 11);
    let syn::Item::Struct(item) = &file.items[0] else {
        panic!("the struct comes first");
    };
    assert_eq!(item.attrs.len(), 1);
    assert_eq!(item.fields.len(), 2);
}

/// Every item that names a deprecated container names it through a hidden
/// alias that allows `deprecated`: its `Stored`, its `const`, its
/// constructor's impls, its getters, its error functions, the error enum's
/// `Error` and `From`, and a factory's call; its singletons are written and
/// read under an allow of their own, and nothing else allows `deprecated`,
/// so that `drawer`, a function the user names, still warns if it is
/// deprecated.
#[test]
fn every_item_naming_a_deprecated_container_names_it_through_a_hidden_alias() {
    let plan = plan_for(parse_quote! {
        #[deprecated = "use Store"]
        pub struct Shop {
            #[singleton]
            config: Arc<Config>,
            #[transient(deps = [config], build = constructor(drawer), fallible = true, error = Jammed)]
            till: Till,
            #[transient(deps = [config], build = factory)]
            basket: Basket,
        }
    });

    insta::assert_snapshot!(pretty(emit_container(&plan)));
}

/// A deprecated singleton is written and read under an allow of its own,
/// so that `old_config`, a function the user names, still warns if it is
/// deprecated; a dependent reads it from its local, which needs none.
#[test]
fn a_deprecated_singleton_is_written_and_read_under_an_allow_of_its_own() {
    let plan = plan_for(parse_quote! {
        pub struct Store {
            #[singleton(build = constructor(old_config))]
            #[deprecated = "use cart"]
            config: Arc<Config>,
            #[singleton(deps = [config])]
            db: Arc<Database>,
            #[transient(deps = [config])]
            cart: Cart,
        }
    });

    insta::assert_snapshot!(pretty(emit_container(&plan)));
}

/// Every getter of a deprecated transient, its provider's included, is
/// deprecated as the field is, and `Stored` names it under an allow of its
/// own; those of a transient that is not deprecated are neither.
#[test]
fn a_deprecated_transient_deprecates_its_getters_alone() {
    let plan = plan_for(parse_quote! {
        pub struct Store {
            #[transient]
            #[doc = "Kept off the getters."]
            #[deprecated = "use basket"]
            cart: Cart,
            #[transient(fallible = true)]
            #[deprecated(since = "1.0.0", note = "use basket")]
            till: Till,
            #[transient]
            basket: Basket,
        }
    });

    insta::assert_snapshot!(pretty(emit_container(&plan)));
}
