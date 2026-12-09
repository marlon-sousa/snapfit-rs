use super::*;
use crate::adapters::outbound::test_support::shop_with_an_async_session;

/// The session's provider is async itself, the report's through its chain,
/// and the receipt's is sync.
#[test]
fn a_provider_s_get_is_async_exactly_when_its_transient_s_getter_is() {
    insta::assert_snapshot!(pretty(emit_providers(&shop_with_an_async_session())));
}
