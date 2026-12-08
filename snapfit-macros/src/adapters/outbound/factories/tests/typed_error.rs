use syn::parse_quote;

use super::super::emit_factories;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::compact;

#[test]
fn a_factory_of_a_field_naming_its_error_returns_that_error_as_it_is() {
    let plan = plan_for(parse_quote! {
        pub struct Shop {
            #[transient(fallible = true, error = OpenFailed, build = factory)]
            session: Session,
        }
    });

    assert!(compact(emit_factories(&plan)).contains(
        "fnbuild_session(inputs:ShopSessionInputs)->::std::result::Result<Session,OpenFailed>;"
    ));
}
