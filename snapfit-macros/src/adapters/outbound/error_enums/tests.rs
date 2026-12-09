use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::pretty;

fn shop() -> Plan<'static> {
    plan_for(parse_quote! {
        pub(crate) struct Shop {
            #[singleton]
            vault: Arc<Vault>,
            #[transient(deps = [vault], fallible = true, error = OpenFailed)]
            session: Session,
            #[transient(deps = [session])]
            report: Report,
            #[transient(deps = [session, report], fallible = true, error = ArchiveFull, build = factory)]
            archive: Archive,
            #[transient(deps = [vault], fallible = true)]
            monitor: Monitor,
            #[transient(deps = [session, monitor])]
            dashboard: Dashboard,
        }
    })
}

/// The chains of `session`, `report` and `archive`, which name every error,
/// each get a documented enum, with the container's visibility, allowing
/// private interfaces, with a variant per field in construction order, that
/// says the sentence of `BuildError`, gives the field's own error as its
/// source and converts into a `BuildError` naming the variant's field; those
/// of `monitor` and `dashboard`, and `vault`, a singleton, get none. Each
/// error type a field names gets one source function and one into function.
#[test]
fn each_chain_naming_every_error_gets_an_enum() {
    insta::assert_snapshot!(pretty(emit_error_enums(&shop())));
}

#[test]
fn a_container_whose_fields_name_no_error_gets_no_source_function() {
    let plan = plan_for(parse_quote! {
        struct Shop {
            #[transient(fallible = true)]
            session: Session,
        }
    });

    assert!(emit_error_enums(&plan).is_empty());
}

#[test]
fn a_raw_field_and_container_are_named_without_their_prefix() {
    let plan = plan_for(parse_quote! {
        struct r#Loop {
            #[transient(fallible = true, error = Stuck)]
            r#type: Kind,
        }
    });

    insta::assert_snapshot!(pretty(emit_error_enums(&plan)));
}
