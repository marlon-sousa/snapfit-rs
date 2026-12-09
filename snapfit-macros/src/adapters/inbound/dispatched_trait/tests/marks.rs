use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::*;

#[rstest]
#[case::through_snapfit(quote!(#[snapfit::static_dispatch]))]
#[case::imported(quote!(#[static_dispatch]))]
#[case::through_another_crate(quote!(#[di::static_dispatch(crate = di)]))]
fn a_trait_that_another_mark_follows_is_read_as_marked_again_through_any_path_to_snapfit(
    #[case] mark: TokenStream,
) {
    let item: syn::Item = parse_quote!(
        #[doc = "Where the orders are kept."]
        #mark
        pub trait r#Database {
            fn create() -> Self;
        }
    );

    let attribute = read(quote!(), item);

    let Annotated::MarkedAgain(name) = attribute.annotated else {
        panic!("the trait is marked again");
    };
    assert_eq!(name.to_string(), "Database");
}

#[test]
fn a_trait_with_other_attributes_alone_is_read_as_a_trait() {
    let attribute = read(
        quote!(),
        parse_quote!(
            #[doc = "Where the orders are kept."]
            #[static_dispatch_for(Database as Db)]
            pub trait Database {
                fn find(&self) -> u32;
            }
        ),
    );

    assert!(attribute.annotated.is_trait());
}
