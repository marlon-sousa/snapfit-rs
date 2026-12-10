use crate::__private::BuildResult;
use crate::BuildError;

use super::{Draining, Stopped};

fn failure(field: &'static str) -> BuildError {
    Err::<(), _>("offline")
        .into_build_result("App", field)
        .unwrap_err()
}

#[test]
fn a_build_with_no_failure_is_not_stopped_and_gives_its_value() {
    let draining = Draining::<BuildError>::default();

    assert!(draining.stopped().is_none());
    assert_eq!(draining.finish(Ok::<_, Stopped<BuildError>>(3)).unwrap(), 3);
}

#[test]
fn a_failure_stops_the_builds_that_have_not_started() {
    let draining = Draining::default();

    draining.fail(failure("db"));

    assert!(draining.stopped().is_some());
}

#[test]
fn the_first_failure_is_the_one_returned() {
    let draining = Draining::default();

    let stopped = draining.fail(failure("db"));
    draining.fail(failure("cache"));

    assert_eq!(
        draining.finish(Err::<u8, _>(stopped)).unwrap_err().field(),
        "db"
    );
}

#[test]
fn a_kept_failure_is_returned_even_when_every_value_was_built() {
    let draining = Draining::default();

    draining.fail(failure("db"));

    assert_eq!(
        draining
            .finish(Ok::<_, Stopped<BuildError>>(3))
            .unwrap_err()
            .field(),
        "db"
    );
}
