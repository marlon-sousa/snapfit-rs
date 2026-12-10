use super::*;

#[test]
fn a_type_key_without_self_paths_drops_each_self_that_starts_a_path() {
    let spelled = |text: &str| TypeKey::new(text).without_self_paths();

    assert_eq!(spelled("self::Mock"), "Mock");
    assert_eq!(spelled("Cache<self::Order>"), "Cache<Order>");
    assert_eq!(
        spelled("self::Cache<self::Order, self::Item>"),
        "Cache<Order, Item>"
    );
    assert_eq!(spelled("crate::shop::Mock"), "crate::shop::Mock");
    assert_eq!(spelled("itself::Mock"), "itself::Mock");
    assert_eq!(spelled("Self::Mock"), "Self::Mock");
    assert_eq!(spelled("self::self::Mock"), "self::Mock");
    assert_eq!(spelled("super::self::Mock"), "super::self::Mock");
    assert_eq!(spelled("&self::Mock"), "&Mock");
}
