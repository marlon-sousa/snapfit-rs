use syn::parse_quote;

use super::*;
use crate::adapters::syntax::NamedType;
use crate::domain::{DomainError, StaticDispatchProblem, Variant};

mod refusals;

fn read(attrs: Vec<syn::Attribute>) -> Result<DispatchDeclarations, DomainErrors> {
    read_dispatch_declarations(&attrs)
}

fn names(variants: &[Variant<NamedType>]) -> Vec<&str> {
    variants
        .iter()
        .map(|variant| variant.name.as_str())
        .collect()
}

fn problems(attrs: Vec<syn::Attribute>) -> Vec<String> {
    read(attrs)
        .unwrap_err()
        .into_iter()
        .map(|error| error.to_string())
        .collect()
}

#[test]
fn a_declaration_reads_its_trait_and_its_name() {
    let DispatchDeclarations {
        declarations,
        extensions,
    } = read(vec![
        parse_quote!(#[derive(Debug)]),
        parse_quote!(#[static_dispatch_for(shop::Store<Order> as Orders,)]),
        parse_quote!(#[extend_static_dispatch(Orders, [Mock])]),
        parse_quote!(#[static_dispatch_for(Database as Db)]),
    ])
    .unwrap();

    let [orders, db] = declarations.as_slice() else {
        panic!("two declarations");
    };
    assert_eq!(orders.name.as_str(), "Orders");
    assert_eq!(orders.position, AttributePosition(0));
    let trait_path = &orders.syntax.trait_path;
    assert_eq!(
        compact_type_tokens(quote::quote!(#trait_path)),
        "shop::Store<Order>"
    );
    assert_eq!(db.position, AttributePosition(2));

    let [extension] = extensions.as_slice() else {
        panic!("one extension");
    };
    assert_eq!(extension.name.as_str(), "Orders");
    assert_eq!(extension.position, AttributePosition(1));
    assert_eq!(names(&extension.variants), ["Mock"]);
}

#[test]
fn a_comma_between_angle_brackets_belongs_to_its_type() {
    let DispatchDeclarations {
        declarations,
        extensions,
    } = read(vec![
        parse_quote!(#[static_dispatch_for(Store<u8, u16> as Pair)]),
        parse_quote!(#[extend_static_dispatch(Pair, [Boxed<dyn Fn(u8) -> u16, u8>])]),
    ])
    .unwrap();

    let [pair] = declarations.as_slice() else {
        panic!("one declaration");
    };
    let trait_path = &pair.syntax.trait_path;
    assert_eq!(
        compact_type_tokens(quote::quote!(#trait_path)),
        "Store<u8, u16>"
    );
    assert_eq!(
        names(&extensions[0].variants),
        ["Boxed<dyn Fn(u8) -> u16, u8>"]
    );
}

#[test]
fn only_what_reads_is_kept_for_a_refused_container_a_declaration_s_name_without_its_settings() {
    let DispatchDeclarations {
        declarations,
        extensions,
    } = read_readable_dispatch_declarations(&[
        parse_quote!(#[static_dispatch_for(Database as Db, extra = [MySql])]),
        parse_quote!(#[static_dispatch_for(Clock as Clocks)]),
        parse_quote!(#[extend_static_dispatch(Clocks)]),
        parse_quote!(#[extend_static_dispatch(Clocks, [Fixed])]),
    ]);

    let names: Vec<_> = declarations
        .iter()
        .map(|declaration| declaration.name.as_str())
        .collect();
    assert_eq!(names, ["Db", "Clocks"]);
    let [extension] = extensions.as_slice() else {
        panic!("one extension");
    };
    assert_eq!(extension.position, AttributePosition(3));
}

#[test]
fn an_extension_reads_a_list_a_macro_passes_as_one_value_and_an_empty_one() {
    let list = proc_macro2::Group::new(proc_macro2::Delimiter::None, quote::quote!([Mock]));
    let DispatchDeclarations { extensions, .. } = read(vec![
        parse_quote!(#[extend_static_dispatch(Db, #list)]),
        parse_quote!(#[extend_static_dispatch(Db, [])]),
    ])
    .unwrap();

    let [passed, empty] = extensions.as_slice() else {
        panic!("two extensions");
    };
    assert_eq!(names(&passed.variants), ["Mock"]);
    assert!(empty.variants.is_empty());
}

#[test]
fn a_dispatched_type_s_name_written_raw_is_read_plain_as_a_field_s_name_is() {
    let DispatchDeclarations {
        declarations,
        extensions,
    } = read(vec![
        parse_quote!(#[static_dispatch_for(Database as r#Db)]),
        parse_quote!(#[extend_static_dispatch(r#Db, [Mock])]),
    ])
    .unwrap();

    assert_eq!(declarations[0].name.as_str(), "Db");
    assert_eq!(extensions[0].name.as_str(), "Db");
}

#[test]
fn an_extension_keeps_a_raw_name_as_written_and_keys_it_as_the_plain_one() {
    let DispatchDeclarations { extensions, .. } = read(vec![parse_quote!(
        #[extend_static_dispatch(Db, [r#Memory, Memory])]
    )])
    .unwrap();

    let [extension] = extensions.as_slice() else {
        panic!("one extension");
    };
    let [raw, plain] = extension.variants.as_slice() else {
        panic!("two variants");
    };
    assert_eq!(names(&extension.variants), ["r#Memory", "Memory"]);
    assert_eq!(raw.key, plain.key);
}

#[test]
fn an_extension_with_a_lifetime_after_a_type_is_keyed_as_an_implementation_written_alike() {
    let DispatchDeclarations { extensions, .. } = read(vec![parse_quote!(
        #[extend_static_dispatch(Db, [Foo<u8, 'static>])]
    )])
    .unwrap();

    let [extension] = extensions.as_slice() else {
        panic!("one extension");
    };
    let [variant] = extension.variants.as_slice() else {
        panic!("one variant");
    };
    let implementation: syn::Type = parse_quote!(Foo<u8, 'static>);
    assert_eq!(
        variant.key,
        super::super::type_key::type_key(quote::quote!(#implementation))
    );
    assert_eq!(names(&extension.variants), ["Foo<u8, 'static>"]);
}
