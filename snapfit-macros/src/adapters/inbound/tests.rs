use quote::quote;
use syn::parse_quote;

use super::*;
use crate::adapters::syntax::FieldSyntax;
use crate::domain::{
    AttributePosition, Construction, Constructor, Execution, FunctionName, Introspection,
    Lifecycle, ParentSetting, TypeName, TypeParameters, TypeShape, WrittenType,
};
use crate::test_support::{names, prerequisites};

#[test]
fn every_setting_and_field_is_read_into_the_declaration() {
    let input: syn::ItemStruct = parse_quote! {
        #[static_dispatch_for(DataStore as Stores)]
        #[extend_static_dispatch(Stores, [FakeDb])]
        pub struct AppContainer {
            #[singleton]
            config: Arc<Config>,

            #[singleton(deps = [config], async, build = constructor(connect))]
            db: Arc<Database>,

            #[singleton(deps = [config, db, parent(audit)], build = factory)]
            auth: Arc<AuthService>,

            #[transient(deps = [db])]
            controller: UserController,

            #[singleton(implementation = PostgresDb)]
            store: Arc<Stores>,
        }
    };

    let container = parse_attribute(
        quote!(mode = "async", parent = RootContainer, introspection = true),
        &input,
    )
    .unwrap();

    assert_eq!(container.name.as_str(), "AppContainer");
    assert_eq!(container.mode, Some(Execution::Async));
    assert_eq!(
        container.parent,
        Some(ParentSetting::Named(
            TypeName::new("RootContainer").unwrap()
        ))
    );
    assert_eq!(container.introspection, Introspection::On);
    assert!(container.syntax.attrs.is_empty());

    let [config, db, auth, controller, store] = container.dependencies.as_slice() else {
        panic!("five dependencies");
    };
    assert_eq!(config.shape, TypeShape::Arc);
    assert_eq!(config.construction, None);

    assert_eq!(db.execution, Execution::Async);
    assert_eq!(
        db.construction,
        Some(Construction::Constructor(Constructor::Named(
            FunctionName::new("connect").unwrap()
        )))
    );
    assert_eq!(db.prerequisites, prerequisites(&["config"]));

    assert_eq!(auth.construction, Some(Construction::Factory));
    assert_eq!(auth.prerequisites, prerequisites(&["config", "db"]));
    assert_eq!(auth.parent_prerequisites, names(&["audit"]));

    assert_eq!(controller.lifecycle, Lifecycle::Transient);
    assert_eq!(controller.shape, TypeShape::Value);

    assert_eq!(store.shape, TypeShape::Arc);
    assert_eq!(
        store.written_type,
        WrittenType::Name(TypeName::new("Stores").unwrap())
    );
    assert!(store.implementation.is_named());

    let [stores] = container.dispatched_types.as_slice() else {
        panic!("one dispatched type");
    };
    assert_eq!(stores.name.as_str(), "Stores");
    assert_eq!(stores.position, AttributePosition(0));
    assert_eq!(stores.syntax.name, "Stores");
    let [extension] = container.extensions.as_slice() else {
        panic!("one extension");
    };
    assert_eq!(extension.name.as_str(), "Stores");
    assert_eq!(extension.position, AttributePosition(1));
    assert_eq!(extension.variants.len(), 1);
}

#[test]
fn the_attribute_s_arguments_are_its_settings() {
    let input: syn::ItemStruct = parse_quote! {
        pub struct AppContainer {
            #[singleton]
            config: Arc<Config>,
        }
    };

    let container = parse_attribute(quote!(mode = "sync"), &input).unwrap();

    assert_eq!(container.mode, Some(Execution::Sync));
}

#[test]
fn a_field_keeps_its_own_syntax_without_snapfit_attributes() {
    let input: syn::ItemStruct = parse_quote! {
        struct App {
            /// The configuration.
            #[singleton]
            pub(crate) config: std::sync::Arc<Config>,
        }
    };

    let container = parse_attribute(quote!(), &input).unwrap();

    let FieldSyntax {
        ident,
        attrs,
        ty,
        arc_inner: inner,
        vis,
        ..
    } = &container.dependencies[0].syntax;
    assert_eq!(ident, "config");
    assert_eq!(attrs.len(), 1);
    assert_eq!(quote!(#ty).to_string(), "std :: sync :: Arc < Config >");
    assert_eq!(quote!(#inner).to_string(), "Config");
    assert_eq!(quote!(#vis).to_string(), "pub (crate)");
}

#[test]
fn type_parameters_are_reported_for_the_domain_to_judge() {
    let input: syn::ItemStruct = parse_quote! {
        struct Repo<T> {
            #[singleton]
            store: T,
        }
    };

    let container = parse_attribute(quote!(), &input).unwrap();

    assert_eq!(container.type_parameters, TypeParameters::Declared);
}

mod errors;
