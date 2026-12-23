use super::*;
use crate::domain::TypeKey;
use crate::test_support::type_name;

/// The syntax may hold what the domain does not read, such as the allows of
/// the field, so no naming is lost.
#[test]
fn a_type_named_again_as_it_is_spelled_is_held_once_beside_each_such_naming() {
    let named = |syntax| Variant::new(type_name("Mock"), TypeKey::new("Mock"), syntax);

    let held = held_once([named("Mock"), named("Mock, allowed")].iter());

    assert_eq!(held.variants, [named("Mock")]);
    assert!(held.respelled.is_empty());
    assert_eq!(held.repeated, [Respelling::new("Mock", "Mock, allowed")]);
}
