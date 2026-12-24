use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::pretty;

/// The transient `cart` gets no field, and the user's own allow stays.
#[test]
fn the_struct_keeps_the_users_attributes_visibility_and_field_order() {
    let plan = plan_for(parse_quote! {
        /// The shop.
        #[derive(Clone, Debug)]
        pub(crate) struct Shop {
            /// Checkout carts.
            #[transient(deps = [config])]
            cart: Cart,
            #[singleton(deps = [config])]
            #[allow(dead_code)]
            pub db: Arc<Database>,
            /// Loaded first.
            #[singleton]
            config: Arc<Config>,
        }
    });

    insta::assert_snapshot!(pretty(emit_struct_definition(&plan)));
}

#[test]
fn a_private_struct_stays_private() {
    let plan = plan_for(parse_quote! {
        struct Hidden {
            #[singleton]
            config: Arc<Config>,
        }
    });

    insta::assert_snapshot!(pretty(emit_struct_definition(&plan)));
}

/// No field allows dead code: the hidden `Stored` impl reads each singleton,
/// raw or underscored names included, and names each transient's getter and
/// provider getter, and a `const` names the container's constructor.
#[test]
fn the_container_reads_every_singleton_and_names_every_getter_and_its_constructor() {
    let plan = plan_for(parse_quote! {
        struct Shop {
            #[singleton]
            _config: Arc<Config>,
            #[singleton]
            r#type: Arc<Kind>,
            #[transient]
            _cache: Cache,
            #[transient(deps = [r#type])]
            r#ref: Reference,
        }
    });

    insta::assert_snapshot!(pretty(emit_struct_definition(&plan)));
}

/// The snapshots, laid out through syn, leave the empty generics out.
#[test]
fn the_struct_is_written_with_empty_generics_so_that_rustc_suggests_no_type_parameter() {
    let plan = plan_for(parse_quote! {
        struct Shop {
            #[singleton]
            config: Arc<Config>,
        }
    });

    let tokens = emit_struct_definition(&plan).to_string();

    assert!(tokens.starts_with("struct Shop < > {"), "{tokens}");
}
