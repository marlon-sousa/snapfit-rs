use rstest::rstest;

use super::*;

#[rstest]
#[case::nothing(Binding::Nothing, false)]
#[case::received(Binding::Received, false)]
#[case::received_and_awaited(Binding::ReceivedAndAwaited, true)]
#[case::everything(Binding::Everything, true)]
fn what_is_awaited_is_bound_unless_a_factory_builds_the_transient_or_it_is_a_singleton(
    #[case] binding: Binding,
    #[case] expected: bool,
) {
    assert_eq!(binding.binds_awaited(), expected);
}
