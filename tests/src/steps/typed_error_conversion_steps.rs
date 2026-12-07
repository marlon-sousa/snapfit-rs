//! Steps reading the enum a typed getter returns as snapfit's own error.

use std::error::Error;

use cucumber::then;
use snapfit::BuildError;

use crate::typed_error_containers::ArchiveFull;
use crate::typed_error_world::Failure;
use crate::world::ContainerWorld;

#[then(expr = "the error should say that snapfit could not build the field {word} of Terminal")]
fn then_enum_says(world: &mut ContainerWorld, field: String) {
    let Failure::Archive(error) = world.built.typed_errors.failure() else {
        panic!("the archive's getter must return its own enum");
    };
    assert_eq!(
        error.to_string(),
        format!("snapfit could not build the field `{field}` of `Terminal`")
    );
}

#[then("its source should be the archive's own error")]
fn then_source_is_archive_full(world: &mut ContainerWorld) {
    let source = match world.built.typed_errors.failure() {
        Failure::Archive(error) => error.source(),
        Failure::Boxed(error) => error.source(),
        Failure::Session(_) | Failure::Report(_) | Failure::Relayed(_) => {
            panic!("the archive must have failed")
        }
    };
    assert_eq!(
        source.and_then(|source| source.downcast_ref::<ArchiveFull>()),
        Some(&ArchiveFull)
    );
}

#[then(expr = "snapfit's error should name the field {word} of Terminal")]
fn then_build_error_names(world: &mut ContainerWorld, field: String) {
    let error = boxed(world.built.typed_errors.failure());

    assert_eq!(
        error.to_string(),
        format!("snapfit could not build the field `{field}` of `Terminal`")
    );
    assert_eq!(error.container(), "Terminal");
    assert_eq!(error.field(), field);
}

#[then(expr = "its source should say {string}")]
fn then_source_says(world: &mut ContainerWorld, words: String) {
    let source = boxed(world.built.typed_errors.failure()).source();

    assert_eq!(source.map(ToString::to_string), Some(words));
}

#[then("the archive's own error should be taken back from it by downcast")]
fn then_downcast(world: &mut ContainerWorld) {
    let Failure::Boxed(error) = world.built.typed_errors.take_failure() else {
        panic!("the function must return snapfit's error");
    };
    assert_eq!(error.downcast::<ArchiveFull>().ok(), Some(ArchiveFull));
}

fn boxed(failure: &Failure) -> &BuildError {
    let Failure::Boxed(error) = failure else {
        panic!("the getter must return snapfit's error");
    };
    error
}
