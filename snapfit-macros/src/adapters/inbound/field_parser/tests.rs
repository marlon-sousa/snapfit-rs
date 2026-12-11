use quote::format_ident;
use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::domain::{
    Construction, Constructor, Execution, FunctionName, Lifecycle, Prerequisite, TypeName,
    TypeShape, WrittenType,
};
use crate::test_support::{labelled, prerequisites};

mod attribute_shape;
mod lifecycles;

/// The field read with every setting it refuses as an error, as the
/// container reports them.
pub(super) fn parsed_field(field: &syn::Field) -> Result<FieldDeclaration, DomainErrors> {
    parse_field(field).and_then(Accepted::finish)
}

fn message(field: &syn::Field) -> String {
    let errors: Vec<_> = parsed_field(field).unwrap_err().into_iter().collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    errors[0].to_string()
}

#[test]
fn a_singleton_reads_its_prerequisites_execution_and_constructor() {
    let field: syn::Field = parse_quote! {
        #[singleton(deps = [config], async = true, build = constructor(connect))]
        db: std::sync::Arc<Database>
    };

    let dependency = parsed_field(&field).unwrap();

    assert_eq!(dependency.name.as_str(), "db");
    assert_eq!(dependency.prerequisites, prerequisites(&["config"]));
    assert_eq!(dependency.syntax.setters, [format_ident!("config")]);
    assert_eq!(dependency.lifecycle, Lifecycle::Singleton);
    assert_eq!(dependency.execution, Execution::Async.into());
    assert_eq!(
        dependency.construction,
        Some(Construction::Constructor(Constructor::Named(
            FunctionName::new("connect").unwrap()
        )))
    );
    assert_eq!(dependency.shape, TypeShape::Arc);
    assert_eq!(
        dependency.written_type,
        WrittenType::Name(TypeName::new("Database").unwrap())
    );
}

#[test]
fn a_raw_identifier_is_read_without_its_prefix() {
    let field: syn::Field = parse_quote! {
        #[singleton(build = builder, deps = [r#type, r#loop = config, "r#mod"])]
        r#match: std::sync::Arc<Database>
    };

    let dependency = parsed_field(&field).unwrap();

    assert_eq!(dependency.name.as_str(), "match");
    assert_eq!(
        dependency.prerequisites,
        [
            Prerequisite::new(DependencyName::new("type").unwrap()),
            labelled("config", "loop"),
            Prerequisite::new(DependencyName::new("mod").unwrap()),
        ]
    );
    assert_eq!(
        dependency.syntax.setters,
        [
            format_ident!("r#type"),
            format_ident!("r#loop"),
            format_ident!("r#mod")
        ]
    );
}

#[test]
fn a_dispatch_field_is_refused_naming_static_dispatch_for() {
    let field: syn::Field = parse_quote! {
        #[dispatch(PostgresDb, MockDb)]
        db: Arc<dyn Send + Sync + Database>
    };

    let errors: Vec<_> = parsed_field(&field).unwrap_err().into_iter().collect();

    assert_eq!(
        errors,
        [DomainError::StaticDispatch(
            StaticDispatchProblem::OldAttribute {
                dependency: DependencyName::new("db").unwrap(),
            }
        )]
    );
}

fn name(text: &str) -> TypeName {
    TypeName::new(text).unwrap()
}

#[rstest]
#[case::arc_of_a_name(parse_quote!(Arc<Db>), WrittenType::Name(name("Db")))]
#[case::raw_name(parse_quote!(Arc<r#Db>), WrittenType::Name(name("Db")))]
#[case::bare_name(parse_quote!(Db), WrittenType::Name(name("Db")))]
#[case::arc_by_path(parse_quote!(::std::sync::Arc<Db>), WrittenType::Name(name("Db")))]
#[case::path(
    parse_quote!(Arc<crate::shop::Db>),
    WrittenType::Path {
        last: name("Db"),
        written: "crate::shop::Db".to_owned(),
    }
)]
#[case::generic(parse_quote!(Arc<Cache<Db>>), WrittenType::Other)]
#[case::trait_object(parse_quote!(Arc<dyn Db>), WrittenType::Other)]
fn a_field_s_value_type_is_read_as_a_name_a_path_or_neither(
    #[case] ty: syn::Type,
    #[case] expected: WrittenType,
) {
    let field: syn::Field = parse_quote! {
        #[singleton]
        db: #ty
    };
    assert_eq!(parsed_field(&field).unwrap().written_type, expected);
}

#[test]
fn an_arc_of_a_trait_object_is_reported_as_one_for_the_domain_to_judge() {
    let field: syn::Field = parse_quote! {
        #[singleton]
        plugin: Arc<dyn Database + Send + Sync>
    };

    assert_eq!(
        parsed_field(&field).unwrap().shape,
        TypeShape::ArcTraitObject
    );
}

#[rstest]
#[case::no_attribute(
    parse_quote!(config: Arc<Config>),
    "field 'config' has no snapfit attribute; add #[singleton] to have the container build it once, or #[transient] for a fresh value on every get"
)]
#[case::two_lifecycles(
    parse_quote!(#[singleton] #[transient] config: Arc<Config>),
    "field 'config' cannot declare multiple lifecycle attributes"
)]
fn attributes_that_cannot_be_read_together_are_refused(
    #[case] field: syn::Field,
    #[case] expected: &str,
) {
    assert_eq!(message(&field), expected);
}

#[rstest]
#[case::cfg(parse_quote!(#[cfg(test)]))]
#[case::cfg_attr(parse_quote!(#[cfg_attr(test, allow(dead_code))]))]
#[case::raw_cfg(parse_quote!(#[r#cfg(test)]))]
#[case::raw_cfg_attr(parse_quote!(#[r#cfg_attr(test, allow(dead_code))]))]
fn a_conditional_field_is_refused_together_with_its_attribute_errors(
    #[case] condition: syn::Attribute,
) {
    let field: syn::Field = parse_quote! {
        #condition
        #[singleton]
        #[transient]
        config: Arc<Config>
    };

    let errors: Vec<_> = parsed_field(&field).unwrap_err().into_iter().collect();

    assert_eq!(errors.len(), 2);
    assert_eq!(
        errors[0].subject(),
        Some(&DependencyName::new("config").unwrap())
    );
    assert!(
        errors[0]
            .to_string()
            .contains("cannot use #[cfg] or #[cfg_attr]")
    );
}

#[test]
fn a_label_that_is_not_a_single_name_is_refused_with_how_to_write_one() {
    let field: syn::Field = parse_quote! {
        #[singleton(deps = [disk = files::folder], build = builder)]
        writer: Arc<SiteWriter>
    };

    assert_eq!(
        message(&field),
        "field 'writer': the deps entry 'disk = files::folder' is not a label; write the setter, then '=', then the field, each a single name, such as disk = folder_files"
    );
}
