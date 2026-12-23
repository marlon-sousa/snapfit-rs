//! Tests: a setting written again beside a setting darling cannot read.

use quote::quote;

use super::super::*;
use crate::domain::Introspection;

fn placed<T>(place: Place, value: T) -> Placed<T> {
    Placed::new(place, value)
}

#[test]
fn a_setting_written_again_is_refused_beside_darlings_problem() {
    let unreadable =
        ContainerAttrMeta::from_tokens(quote!(bogus, introspection = true, introspection = 3))
            .unwrap_err();

    assert!(matches!(
        unreadable.problem.value,
        ArgumentProblem::Unreadable(_)
    ));
    assert_eq!(
        unreadable.further,
        [placed(
            Place::at(2),
            ArgumentProblem::RepeatedSetting("introspection".to_string())
        )]
    );
    assert_eq!(
        unreadable.settings,
        [
            placed(
                Place::at(1),
                ContainerAttrMeta {
                    introspection: Some(Enclosable::Value(IntrospectionMeta::Written(
                        Introspection::On
                    ))),
                    ..ContainerAttrMeta::default()
                }
            ),
            placed(
                Place::at(2),
                ContainerAttrMeta {
                    introspection: Some(Enclosable::Value(IntrospectionMeta::NotABoolean(
                        "3".to_owned()
                    ))),
                    ..ContainerAttrMeta::default()
                }
            )
        ]
    );
}
