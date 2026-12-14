use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use crate::adapters::parsed_attribute;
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

            #[singleton(deps = [config], async = true, build = constructor(connect))]
            db: Arc<Database>,

            #[singleton(deps = [config, db, parent(audit)], build = factory)]
            auth: Arc<AuthService>,

            #[transient(deps = [db])]
            controller: UserController,

            #[singleton(implementation = PostgresDb)]
            store: Arc<Stores>,
        }
    };

    let container =
        parsed_attribute(quote!(parent = RootContainer, introspection = true), &input).unwrap();

    assert_eq!(container.name.as_str(), "AppContainer");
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

    assert_eq!(db.execution, Execution::Async.into());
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

/// A container holding one singleton, for tests of its attribute alone.
fn app_container() -> syn::ItemStruct {
    parse_quote! {
        pub struct AppContainer {
            #[singleton]
            config: Arc<Config>,
        }
    }
}

#[test]
fn the_attribute_s_arguments_are_its_settings() {
    let container = parsed_attribute(quote!(introspection = true), &app_container()).unwrap();

    assert_eq!(container.introspection, Introspection::On);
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

    let container = parsed_attribute(quote!(), &input).unwrap();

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

    let container = parsed_attribute(quote!(), &input).unwrap();

    assert_eq!(container.type_parameters, TypeParameters::Declared);
}

#[rstest]
#[case::parent_in_parentheses(quote!(parent(RootContainer)), Some(ParentSetting::Enclosed), Introspection::Off)]
#[case::parent_in_empty_braces(quote!(parent{}), Some(ParentSetting::Enclosed), Introspection::Off)]
#[case::introspection_in_square_brackets(quote!(introspection[true]), None, Introspection::On)]
fn a_planned_setting_in_brackets_is_still_a_use_of_its_feature(
    #[case] args: TokenStream,
    #[case] parent: Option<ParentSetting>,
    #[case] introspection: Introspection,
) {
    let container = parsed_attribute(args, &app_container()).unwrap();

    assert_eq!(container.parent, parent);
    assert_eq!(container.introspection, introspection);
}

#[rstest]
#[case::false_in_braces(quote!(introspection{false}), "braces")]
#[case::not_a_boolean(quote!(introspection[maybe]), "square brackets")]
#[case::empty(quote!(introspection()), "parentheses")]
fn introspection_in_brackets_holding_no_true_is_told_to_write_false(
    #[case] args: TokenStream,
    #[case] brackets: &str,
) {
    let errors = parsed_attribute(args, &app_container()).unwrap_err();

    assert_eq!(
        errors.iter().map(ToString::to_string).collect::<Vec<_>>(),
        [format!(
            "introspection takes its value after '=', not in {brackets}; write introspection = false, or leave introspection out"
        )]
    );
}

mod concurrency;
mod errors;
mod planned_values;
mod quoted_order;
