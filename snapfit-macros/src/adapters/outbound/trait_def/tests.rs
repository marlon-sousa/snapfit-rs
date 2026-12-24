use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::adapters::read_dispatch_attribute;
use crate::use_cases::plan_dispatch;

fn written_back(item: &syn::Item) -> String {
    let attribute = read_dispatch_attribute(&quote!(), item).unwrap();
    let plan = plan_dispatch(&attribute).unwrap();
    emit_trait_definition(plan.syntax).to_string()
}

/// Laid out through syn, as the snapshots are, the trait would lose its
/// empty generics and its colon.
#[test]
fn a_trait_with_no_parameters_or_supertraits_is_written_with_empty_generics_and_a_colon() {
    let tokens = written_back(&parse_quote!(
        pub trait Database {
            fn find(&self, id: u32) -> Option<Order>;
        }
    ));

    assert!(
        tokens.starts_with("pub trait Database < > : { fn find"),
        "{tokens}"
    );
}

#[rstest]
#[case::parameters_supertraits_and_a_where_clause(parse_quote!(
    /// Keeps items.
    #[allow(dead_code)]
    pub(crate) trait Store<'a, T: Clone = u32, const N: usize = 3>: Send + Named<T> + 'a
    where
        T: 'a,
    {
        type Row;
        fn put(&self, item: &'a T) -> Self::Row;
        fn count(&self) -> usize {
            N
        }
    }
))]
#[case::attributes_inside_the_braces(parse_quote!(
    #[doc = "outside"]
    trait Store<T>: Send {
        #![doc = "inside"]
        fn put(&self, item: T);
    }
))]
fn everything_else_the_user_wrote_is_written_back_as_written(#[case] item: syn::Item) {
    assert_eq!(written_back(&item), quote!(#item).to_string());
}
