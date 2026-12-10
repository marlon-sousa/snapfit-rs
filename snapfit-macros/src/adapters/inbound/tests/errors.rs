use quote::quote;
use syn::parse_quote;

use super::super::*;
use crate::adapters::parsed_attribute;

fn messages(errors: DomainErrors) -> Vec<String> {
    errors.into_iter().map(|error| error.to_string()).collect()
}

#[test]
fn every_bad_field_is_reported_at_once() {
    let input: syn::ItemStruct = parse_quote! {
        struct Repo<T> {
            #[singleton(build = constructor("connect"))]
            db: Arc<Database>,
            config: Arc<Config>,
            #[cfg(test)]
            #[singleton]
            metrics: Metrics,
        }
    };

    let errors = messages(parsed_attribute(quote!(), &input).unwrap_err());

    assert_eq!(
        errors,
        [
            "constructor \"connect\" on field 'db' must be written without quotes: build = constructor(connect)",
            "field 'config' has no snapfit attribute; add #[singleton] to have the container build it once, or #[transient] for a fresh value on every get",
            "field 'metrics' cannot use #[cfg] or #[cfg_attr]; conditional dependencies are not supported",
        ]
    );
}

#[test]
fn a_tuple_struct_cannot_be_a_container() {
    let tuple_struct: syn::ItemStruct = parse_quote! { struct Bad(Arc<Config>); };

    assert_eq!(
        messages(parsed_attribute(quote!(), &tuple_struct).unwrap_err()),
        ["tuple structs are not supported by #[container]; use named fields"]
    );
}

#[test]
fn a_second_container_attribute_is_refused() {
    let input: syn::ItemStruct = parse_quote! {
        #[container(introspection = true)]
        struct App {}
    };

    assert_eq!(
        messages(parsed_attribute(quote!(introspection = true), &input).unwrap_err()),
        ["multiple #[container] attributes are not allowed"]
    );
}

#[test]
fn a_container_attribute_after_the_macro_is_a_second_declaration() {
    let input: syn::ItemStruct = parse_quote! {
        #[container(introspection = true)]
        struct App {}
    };

    assert_eq!(
        messages(parsed_attribute(quote!(), &input).unwrap_err()),
        ["multiple #[container] attributes are not allowed"]
    );
}

#[test]
fn every_bad_container_setting_is_reported_with_the_bad_fields() {
    let input: syn::ItemStruct = parse_quote! {
        struct Shop {
            config: Arc<Config>,
        }
    };

    let errors = messages(
        parsed_attribute(
            quote!(
                concurrent_build = "yes",
                field_defaults(leaf_build = factory),
                crate
            ),
            &input,
        )
        .unwrap_err(),
    );

    assert_eq!(errors.len(), 4, "{errors:?}");
    assert!(errors[0].starts_with("concurrent_build takes true or false"));
    assert!(errors[1].starts_with("leaf_build = factory cannot build"));
    assert!(errors[2].starts_with("the setting 'crate' needs a value"));
    assert!(errors[3].starts_with("field 'config' has no snapfit attribute"));
}

#[test]
fn every_bad_container_setting_is_reported_beside_one_that_does_not_read() {
    let input: syn::ItemStruct = parse_quote! {
        struct Shop {
            #[singleton(build = frobnicate, bogus)]
            config: Arc<Config>,
        }
    };

    let errors = messages(
        parsed_attribute(
            quote!(field_defaults(leaf_build = frobnicate), bogus, parent = ""),
            &input,
        )
        .unwrap_err(),
    );

    assert_eq!(
        errors,
        [
            "Unknown field: `bogus`. Available values: `concurrent_build`, `crate`, `field_defaults`, `introspection`, `parent`",
            "leaf_build = frobnicate cannot build the container's fields that have no deps; write leaf_build = default, or leaf_build = constructor with the function's name in brackets, such as leaf_build = constructor(open)",
            "a type name cannot be blank",
            "field 'config': Unknown field: `bogus`. Available values: `async`, `build`, `context`, `deps`, `error`, `fallible`, `implementation`, `implementations`",
            "build = frobnicate on field 'config' is not a way to build a field; write build = default, build = factory, build = builder, or build = constructor(frobnicate) to call a function of that name",
        ]
    );
}
