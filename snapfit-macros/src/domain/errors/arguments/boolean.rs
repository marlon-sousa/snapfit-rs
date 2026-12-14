//! Error: what is wrong with a setting that takes `true` or `false`, such
//! as `async`, `fallible` or `concurrent_build`. Plays the role of its parent.

use derive_more::Display;

use super::Enclosure;

#[derive(Debug, Clone, PartialEq, Eq, Display)]
pub(crate) enum BooleanProblem {
    #[display(
        "fallible needs a value; write fallible = true to have the container return the field's error, or leave fallible out"
    )]
    BareFallible,
    #[display(
        "fallible takes its value after '=', not in {_0}; write fallible = true, or fallible = false"
    )]
    FallibleEnclosed(Enclosure),
    /// The value as written, such as `"yes"`.
    #[display("fallible takes true or false, not {_0}; write fallible = true, or fallible = false")]
    NotAFallibleValue(String),
    #[display(
        "async needs a value; write async = true to have the container await what builds the field, or leave async out"
    )]
    BareAsync,
    #[display("async takes its value after '=', not in {_0}; write async = true, or async = false")]
    AsyncEnclosed(Enclosure),
    /// The value as written, such as `"yes"`.
    #[display("async takes true or false, not {_0}; write async = true, or async = false")]
    NotAnAsyncValue(String),
    #[display(
        "async in field_defaults needs a value; write async = true to have the container await what builds each field that does not say, or leave async out"
    )]
    BareDefaultAsync,
    #[display(
        "fallible in field_defaults needs a value; write fallible = true to have the container return the error of each field that does not say, or leave fallible out"
    )]
    BareDefaultFallible,
    #[display("the setting 'concurrent_build' needs a value, such as concurrent_build = true")]
    BareConcurrentBuild,
    #[display(
        "concurrent_build takes its value after '=', not in {_0}; write concurrent_build = true, or concurrent_build = false"
    )]
    ConcurrentBuildEnclosed(Enclosure),
    /// The value as written, such as `"true"`.
    #[display(
        "concurrent_build takes true or false, not {_0}; write concurrent_build = true, or concurrent_build = false"
    )]
    NotAConcurrentBuildValue(String),
    /// The value as written, such as `maybe`.
    #[display(
        "introspection takes true or false, not {_0}; write introspection = false, or leave introspection out"
    )]
    NotAnIntrospectionValue(String),
}
