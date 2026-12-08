use quote::quote;
use syn::parse_quote;

use super::*;
use crate::domain::DeclarationProblem;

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

    let text = origins.compile_errors(&errors).to_string();

    assert_eq!(text.matches("compile_error").count(), 2);
    assert!(text.find("tuple structs") < text.find("multiple #[container]"));
}

#[test]
fn the_fallback_struct_is_the_item_without_snapfit_attributes() {
    let fallback = fallback_struct(&item()).to_string();

    let expected = quote! {
        #[derive(Debug)]
        pub struct App {
            #[doc = r" Settings."]
            pub config: Config,
            plain: Plain,
        }
    };
    assert_eq!(fallback, expected.to_string());
}
