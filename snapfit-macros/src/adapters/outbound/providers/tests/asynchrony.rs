use rstest::rstest;

use super::*;
use crate::adapters::outbound::test_support::shop_with_an_async_session;

#[rstest]
#[case::async_itself("ShopSessionProvider", "async")]
#[case::async_through_its_chain("ShopReportProvider", "async")]
#[case::sync("ShopReceiptProvider", "")]
fn a_provider_s_get_is_async_exactly_when_its_transient_s_getter_is(
    #[case] provider: &str,
    #[case] asyncness: &str,
) {
    let code = compact(emit_providers(&shop_with_an_async_session()));

    let start = code.find(&format!("impl{provider}{{#[doc=")).unwrap();
    let get = code[start..].split("}}").next().unwrap();
    assert!(get.contains(&format!("pub{asyncness}fnget(&self)")));
}
