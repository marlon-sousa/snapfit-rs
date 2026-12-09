use quote::quote;
use rstest::rstest;

use super::*;
use crate::test_support::{compact, pretty};

mod dispatched;
mod factories;

/// The messages of the `compile_error!` calls in `tokens`, in order.
fn compile_errors(tokens: &TokenStream) -> Vec<String> {
    let file: syn::File = syn::parse2(tokens.clone()).unwrap();
    file.items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Macro(item) if is_compile_error(&item.mac.path) => Some(
                syn::parse2::<syn::LitStr>(item.mac.tokens.clone())
                    .unwrap()
                    .value(),
            ),
            _ => None,
        })
        .collect()
}

fn is_compile_error(path: &syn::Path) -> bool {
    path.segments
        .last()
        .is_some_and(|segment| segment.ident == "compile_error")
}

fn app_container() -> TokenStream {
    quote! {
        pub struct AppContainer {
            #[singleton]
            config: Arc<Config>,

            #[singleton(deps = [config])]
            db: Arc<Database>,
        }
    }
}

/// A container without a factory gets no factories trait.
#[test]
fn the_attribute_writes_the_struct_its_constructor_and_its_getters() {
    let tokens = container_attribute(quote!(), app_container());

    assert!(compile_errors(&tokens).is_empty());
    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn a_container_with_an_async_singleton_is_built_by_an_async_new() {
    let input = quote! {
        pub struct AppContainer {
            #[singleton(async = true, build = constructor(connect))]
            db: Arc<Database>,
        }
    };

    let tokens = container_attribute(quote!(), input);

    assert!(compile_errors(&tokens).is_empty());
    insta::assert_snapshot!(pretty(tokens));
}

#[rstest]
#[case::async_(quote!(mode = "async"))]
#[case::sync(quote!(mode = "sync"))]
#[case::bare(quote!(mode))]
#[case::not_a_mode(quote!(mode = 3))]
fn mode_is_refused_as_removed_whatever_its_value(#[case] args: TokenStream) {
    assert_eq!(
        compile_errors(&container_attribute(args, app_container())),
        [
            "the setting 'mode' was removed in snapfit 0.5.0, since a container is async when one of its singletons says async = true; remove mode"
        ]
    );
}

#[test]
fn mode_written_twice_is_refused_as_repeated_and_each_copy_as_removed() {
    let removed = "the setting 'mode' was removed in snapfit 0.5.0, since a container is async when one of its singletons says async = true; remove mode";

    assert_eq!(
        compile_errors(&container_attribute(
            quote!(mode = "async", mode = "sync"),
            app_container()
        )),
        [
            "the setting 'mode' is written more than once; keep one",
            removed,
            removed,
        ]
    );
}

#[test]
fn every_problem_is_reported_once_and_the_struct_is_kept() {
    let input = quote! {
        pub struct Broken {
            #[singleton(deps = [b])]
            a: Arc<ServiceA>,
            #[singleton(deps = [a])]
            b: Arc<ServiceB>,
            #[singleton(deps = [confog])]
            db: Arc<Database>,
            #[transient]
            cart: Cart,
        }
    };

    let tokens = container_attribute(quote!(), input);

    assert_eq!(
        compile_errors(&tokens),
        [
            "dependency cycle: a depends on b, which depends on a",
            "unknown dependency 'confog' on field 'db'. You must choose between the dependencies the container can wire: [a, b, cart]",
        ]
    );
    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn a_generic_container_is_refused_until_designed() {
    let input = quote! {
        pub struct Repo<T: Clone> {
            #[singleton]
            store: T,
        }
    };

    assert_eq!(
        compile_errors(&container_attribute(quote!(), input)),
        [
            "generic parameters on container 'Repo' is planned for a future version of snapfit and is not implemented yet"
        ]
    );
}

#[test]
fn input_that_is_not_a_struct_gets_syn_s_own_error() {
    let tokens = container_attribute(
        quote!(),
        quote!(
            fn not_a_struct() {}
        ),
    );

    assert_eq!(compile_errors(&tokens).len(), 1);
}

#[test]
fn a_label_is_refused_on_a_field_not_built_by_a_builder_beside_one_that_is() {
    let built = container_attribute(
        quote!(),
        quote! {
            pub struct Site {
                #[singleton]
                folder_files: Arc<FolderFiles>,
                #[singleton(deps = [disk = folder_files], build = builder)]
                writer: Arc<SiteWriter>,
                #[singleton(deps = [disk = folder_files])]
                reader: Arc<SiteReader>,
            }
        },
    );

    assert_eq!(
        compile_errors(&built),
        [
            "the dependency 'disk = folder_files' of field 'reader' has a label, which names a builder setter; write folder_files alone, or build the field with build = builder"
        ]
    );
}
