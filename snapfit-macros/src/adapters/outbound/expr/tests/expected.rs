//! The code the tests of the expression expect: a value wrapped into a
//! `BuildError`, or checked to be a type.

/// `built`, the code that builds `field` of `App`, wrapped into a `BuildError`.
pub(super) fn wrapped(built: &str, field: &str) -> String {
    format!(
        "match{{let__snapfit_built={built};::snapfit::__private::BuildResult::into_build_result(__snapfit_built,\"App\",\"{field}\")}}{{::std::result::Result::Ok(__snapfit_value)=>__snapfit_value,::std::result::Result::Err(__snapfit_error)=>{{return::std::result::Result::Err(::std::convert::From::from(__snapfit_error))}}}}"
    )
}

/// `value`, checked by a `let` to be `ty`, as a function that is no
/// `async fn` checks the value of a field that names its `implementation`.
pub(super) fn let_checked(value: &str, ty: &str) -> String {
    format!(
        "{{let__snapfit_unchecked={value};{{let__snapfit_checked:{ty}=__snapfit_unchecked;__snapfit_checked}}}}"
    )
}

/// `value`, checked to be `ty` as the return of a closure, as an `async fn`
/// checks the value it awaits for a field that names its `implementation`.
pub(super) fn closure_checked(value: &str, ty: &str) -> String {
    format!("{{let__snapfit_unchecked={value};(||->{ty}{{__snapfit_unchecked}})()}}")
}
