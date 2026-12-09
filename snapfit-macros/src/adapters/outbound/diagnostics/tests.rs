use quote::quote;
use syn::parse_quote;

use super::*;
use crate::domain::DeclarationProblem;
use crate::test_support::pretty;

fn item() -> syn::ItemStruct {
    parse_quote! {
        #[derive(Debug)]
        #[static_dispatch_for(Store as Stores)]
        #[extend_static_dispatch(Stores, [Mock])]
        pub struct App {
            /// Settings.
            #[singleton(deps = [missing])]
            pub config: Config,
            plain: Plain,
        }
    }
}

#[test]
fn every_error_becomes_one_compile_error_in_order() {
    let item = item();
    let origins = Origins::new(&quote!(), &item);
    let first = DomainError::Declaration(DeclarationProblem::TupleStruct);
    let second = DomainError::Declaration(DeclarationProblem::MultipleContainerAttributes);
    let errors = DomainErrors::check(vec![first, second]).unwrap_err();

    let tokens = origins.compile_errors(&errors);

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn the_fallback_struct_is_the_item_without_snapfit_attributes() {
    insta::assert_snapshot!(pretty(fallback_struct(&item())));
}
