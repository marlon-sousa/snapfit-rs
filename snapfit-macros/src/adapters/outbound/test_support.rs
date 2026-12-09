//! Test support: plans built by the real parser and service, as the macro builds them.

use crate::adapters::inbound::parse_attribute;
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::Step;
use crate::use_cases::plan_container;

/// The plan of `item`. Its declaration is leaked, so that the plan, which
/// borrows it, lives as long as the test.
pub(super) fn plan_for(item: syn::ItemStruct) -> Plan<'static> {
    plan_with_settings(proc_macro2::TokenStream::new(), item)
}

/// The plan of `item` under `#[container(settings)]`, leaked as `plan_for`'s.
pub(super) fn plan_with_settings(
    settings: proc_macro2::TokenStream,
    item: syn::ItemStruct,
) -> Plan<'static> {
    let declaration = parse_attribute(settings, &item).unwrap();
    plan_container(Box::leak(Box::new(declaration))).unwrap()
}

pub(super) fn step<'a>(plan: &'a Plan<'_>, name: &str) -> &'a Step<&'a FieldSyntax> {
    plan.declaration_order
        .iter()
        .find(|step| step.name.as_str() == name)
        .unwrap()
}

/// A shop whose transient session is async, whose report is made async by
/// it, whose receipt is sync, and whose terminal holds the session's provider.
pub(super) fn shop_with_an_async_session() -> Plan<'static> {
    plan_for(syn::parse_quote! {
        struct Shop {
            #[singleton]
            vault: Arc<Vault>,
            #[transient(deps = [vault], async = true)]
            session: Session,
            #[transient(deps = [session])]
            report: Report,
            #[transient(deps = [vault])]
            receipt: Receipt,
            #[singleton(deps = [session])]
            terminal: Arc<Terminal>,
        }
    })
}
