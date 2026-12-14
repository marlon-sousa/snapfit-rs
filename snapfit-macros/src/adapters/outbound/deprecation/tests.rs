use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::{plan_for, step};
use crate::test_support::compact;

#[rstest]
#[case::a_deprecated_container(parse_quote!(#[deprecated = "use Store"] struct Shop { #[singleton] config: Arc<Config> }), "__SnapfitShop", "#[allow(deprecated)]#[doc(hidden)]type__SnapfitShop=Shop;")]
#[case::a_container_deprecated_under_a_condition(parse_quote!(#[cfg_attr(test, deprecated)] struct Shop { #[singleton] config: Arc<Config> }), "__SnapfitShop", "#[cfg_attr(test,allow(deprecated))]#[doc(hidden)]type__SnapfitShop=Shop;")]
#[case::a_raw_container(parse_quote!(#[deprecated] struct r#Match { #[singleton] config: Arc<Config> }), "__SnapfitMatch", "#[allow(deprecated)]#[doc(hidden)]type__SnapfitMatch=r#Match;")]
#[case::not_a_container_with_a_deprecated_field_alone(parse_quote!(struct Shop { #[singleton] #[deprecated] config: Arc<Config> }), "Shop", "")]
#[case::not_a_container_that_allows_deprecated(parse_quote!(#[allow(deprecated)] struct Shop { #[singleton] config: Arc<Config> }), "Shop", "")]
fn a_deprecated_container_is_named_through_a_hidden_alias_that_allows_deprecated(
    #[case] item: syn::ItemStruct,
    #[case] name: &str,
    #[case] alias: &str,
) {
    let plan = plan_for(item);

    assert_eq!(container_name(plan.syntax).to_string(), name);
    assert_eq!(compact(deprecated_alias(plan.syntax)), alias);
}

/// Deprecated singletons, or a deprecated container, allow `deprecated`
/// around the struct alone, outside the statements that build them, one
/// allow for each `deprecated`; a container with nothing deprecated is
/// assembled as a plain struct.
#[rstest]
#[case::two_deprecated_singletons(parse_quote!(struct Shop { #[singleton] #[deprecated = "use cart"] config: Arc<Config>, #[singleton] #[deprecated] db: Arc<Database> }), "{#[allow(deprecated)]#[allow(deprecated)]let__snapfit_container=Self{config:__snapfit_config,db:__snapfit_db,};__snapfit_container}")]
#[case::a_deprecated_container(parse_quote!(#[deprecated] struct Shop { #[singleton] config: Arc<Config>, #[singleton] db: Arc<Database> }), "{#[allow(deprecated)]let__snapfit_container=Self{config:__snapfit_config,db:__snapfit_db,};__snapfit_container}")]
#[case::nothing_deprecated(parse_quote!(struct Shop { #[singleton] config: Arc<Config>, #[singleton] db: Arc<Database> }), "Self{config:__snapfit_config,db:__snapfit_db,}")]
fn the_container_is_assembled_under_the_allow_of_what_is_deprecated(
    #[case] item: syn::ItemStruct,
    #[case] expected: &str,
) {
    let plan = plan_for(item);
    let inits = vec![quote!(config: __snapfit_config), quote!(db: __snapfit_db)];

    assert_eq!(compact(assembled(&plan, &inits)), expected);
}

#[rstest]
#[case::a_deprecated_field(quote!(), "config", "(*{#[allow(deprecated)]let__snapfit_field=&self.config;__snapfit_field})", "#[allow(deprecated)]let_=&self.config;")]
#[case::a_field_of_a_deprecated_container(quote!(#[deprecated]), "db", "(*{#[allow(deprecated)]let__snapfit_field=&self.db;__snapfit_field})", "#[allow(deprecated)]let_=&self.db;")]
#[case::a_field_not_deprecated(quote!(), "db", "self.db", "let_=&self.db;")]
fn a_container_field_is_read_and_stored_under_its_own_allow(
    #[case] container_attrs: proc_macro2::TokenStream,
    #[case] field: &str,
    #[case] read: &str,
    #[case] kept: &str,
) {
    let plan = plan_for(parse_quote! {
        #container_attrs
        struct Shop {
            #[singleton]
            #[deprecated = "use cart"]
            config: Arc<Config>,
            #[singleton]
            db: Arc<Database>,
        }
    });
    let field = step(&plan, field).syntax;

    assert_eq!(compact(container_field(plan.syntax, field)), read);
    assert_eq!(compact(stored(plan.syntax, field)), kept);
}
