use super::*;
use crate::domain::errors::accumulated::tests::{failed, subjects};
use crate::test_support::name;

fn add_one(_: &str, total: &mut Vec<u8>) -> Result<(), DomainErrors> {
    total.push(1);
    Ok(())
}

fn fail_a(_: &str, _: &mut Vec<u8>) -> Result<(), DomainErrors> {
    failed("a")
}

fn fail_c(_: &str, _: &mut Vec<u8>) -> Result<(), DomainErrors> {
    failed("c")
}

#[test]
fn a_pipeline_gives_the_model_with_every_step_s_part_when_none_failed() {
    let pipeline = Pipeline::new().step(add_one).step(add_one).step(add_one);

    assert_eq!(pipeline.process("", vec![0]), Ok(vec![0, 1, 1, 1]));
}

#[test]
fn a_pipeline_runs_every_step_and_keeps_every_error_in_order() {
    let pipeline = Pipeline::new().step(fail_a).step(add_one).step(fail_c);

    let errors = pipeline.process("", Vec::new()).unwrap_err();

    assert_eq!(subjects(&errors), [&name("a"), &name("c")]);
}
