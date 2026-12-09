use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::*;

mod arguments;
mod marks;

fn read(args: TokenStream, item: syn::Item) -> DispatchDeclaration {
    read_dispatch_attribute(&args, &item).unwrap()
}

fn trait_of(
    attribute: DispatchDeclaration,
) -> TraitDeclaration<TraitSyntax, syn::TraitItemFn, syn::TraitItemType> {
    match attribute.annotated {
        Annotated::Trait(declaration) => declaration,
        Annotated::MarkedAgain(_) | Annotated::Other => panic!("the attribute is on a trait"),
    }
}

#[test]
fn an_item_that_is_not_a_trait_is_read_as_another_item() {
    let attribute = read(
        quote!(),
        parse_quote!(
            struct Database;
        ),
    );

    assert!(attribute.annotated.is_other());
}

#[test]
fn each_item_of_the_trait_is_read_in_order_with_its_kind() {
    let declaration = trait_of(read(
        quote!(),
        parse_quote!(
            pub unsafe trait Database {
                type Row;
                type Rows<'a>;
                const LIMIT: usize;
                fn find(&self) -> Self::Row;
                sources!();
            }
        ),
    ));

    assert_eq!(declaration.name.as_str(), "Database");
    assert_eq!(declaration.safety, Safety::Unsafe);
    let kinds: Vec<_> = declaration.items.iter().map(kind_of).collect();
    assert_eq!(
        kinds,
        [
            "type Row without parameters",
            "type Rows with parameters",
            "const LIMIT",
            "method find",
            "macro sources",
        ]
    );
}

fn kind_of(item: &PlacedItem<syn::TraitItemFn, syn::TraitItemType>) -> String {
    match &item.declaration {
        ItemDeclaration::Method { name, .. } => format!("method {name}"),
        ItemDeclaration::AssociatedType { name, shape, .. }
            if shape.parameters == crate::domain::TypeParameters::None =>
        {
            format!("type {name} without parameters")
        }
        ItemDeclaration::AssociatedType { name, .. } => format!("type {name} with parameters"),
        ItemDeclaration::AssociatedConst(name) => format!("const {name}"),
        ItemDeclaration::Macro(name) => format!("macro {name}"),
    }
}

#[test]
fn a_macro_call_is_named_by_the_last_segment_of_its_path() {
    let declaration = trait_of(read(
        quote!(),
        parse_quote!(
            trait Database {
                crate::items::sources!();
            }
        ),
    ));

    assert_eq!(
        declaration.items.iter().map(kind_of).collect::<Vec<_>>(),
        ["macro sources"]
    );
}

#[rstest]
#[case::bound_of_a_parameter_in_where(parse_quote!(
    trait Store<T>
    where
        T: Into<Self>,
    {
    }
))]
#[case::bound_of_a_parameter(parse_quote!(trait Store<T: Into<Self>> {}))]
#[case::supertrait_argument(parse_quote!(trait Ranked: Ordered<Self> {}))]
#[case::own_bound_argument(parse_quote!(
    trait Twin
    where
        Self: PartialEq<Self>,
    {
    }
))]
#[case::bounded_type_holding_self(parse_quote!(
    trait Pair
    where
        Option<Self>: Clone,
    {
    }
))]
#[case::associated_type_bounded(parse_quote!(
    trait Rows
    where
        Self::Row: Clone,
    {
        type Row;
    }
))]
#[case::own_bound_naming_an_associated_type(parse_quote!(
    trait Store
    where
        Self: Holder<Self::Item>,
    {
        type Item;
    }
))]
#[case::parameter_default(parse_quote!(trait Store<T = Self> {}))]
fn self_elsewhere_in_the_trait_s_own_bounds_is_read_wherever_it_is_written(
    #[case] item: syn::Item,
) {
    assert!(trait_of(read(quote!(), item)).bounds.is_elsewhere());
}

#[rstest]
#[case::supertraits_and_a_parameter_bound(parse_quote!(
    trait Store<T>: Send + Sync
    where
        T: Clone,
    {
    }
))]
#[case::own_bound(parse_quote!(
    trait Cloned
    where
        Self: Clone + 'static,
    {
    }
))]
#[case::raw_sized(parse_quote!(
    trait Cloned
    where
        Self: r#Sized,
    {
    }
))]
#[case::supertrait_naming_an_associated_type(parse_quote!(
    trait Store: Holder<Self::Item> {
        type Item;
    }
))]
fn self_only_in_bounds_a_match_can_forward_is_forwardable(#[case] item: syn::Item) {
    assert!(trait_of(read(quote!(), item)).bounds.is_forwardable());
}

#[test]
fn a_supertrait_that_names_self_is_not_checked_by_snapfit() {
    let declaration = trait_of(read(
        quote!(),
        parse_quote!(
            trait Store: Named + Holder<Self::Item> + ?Sized + 'static {
                type Item;
            }
        ),
    ));

    let supertraits = &declaration.syntax.supertraits;

    assert_eq!(supertraits.len(), 1);
    assert!(supertraits.iter().all(|bound| bound.path.is_ident("Named")));
}
