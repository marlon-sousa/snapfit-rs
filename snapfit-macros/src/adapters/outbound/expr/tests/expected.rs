//! Test support: the code the tests of the expression expect, a value
//! wrapped into a `BuildError` or checked to be a type.

/// `built`, the code that builds `field` of `App`, wrapped into a `BuildError`.
pub(super) fn wrapped(built: &str, field: &str) -> String {
    format!(
        "match{{let__snapfit_built={built};::snapfit::__private::BuildResult::into_build_result(__snapfit_built,\"App\",\"{field}\")}}{{::std::result::Result::Ok(__snapfit_value)=>__snapfit_value,::std::result::Result::Err(__snapfit_error)=>{{return::std::result::Result::Err(::std::convert::From::from(__snapfit_error))}}}}"
    )
}

/// `value`, checked to be `ty`, as a function that is no `async fn` checks
/// the value of a singleton that names its `implementation`.
pub(super) fn assignment_checked(value: &str, ty: &str) -> String {
    format!("{{let__snapfit_unchecked={value};{}}}", assigned(ty))
}

/// `value` of a field that names its `implementation`, checked to be `ty` by
/// a destructuring assignment inside a closure called where it is written.
pub(super) fn assigned_in_closure(value: &str, ty: &str) -> String {
    format!("{{let__snapfit_unchecked={value};(||{})()}}", assigned(ty))
}

/// `value`, checked to be `ty` as the return of a closure called where it is
/// written.
pub(super) fn closure_checked(value: &str, ty: &str) -> String {
    format!("{{let__snapfit_unchecked={value};(||->{ty}{{__snapfit_unchecked}})()}}")
}

/// The block that checks `__snapfit_unchecked` to be `ty` by a destructuring
/// assignment, for which rustc 1.97 and 1.85 suggest no `.expect`.
fn assigned(ty: &str) -> String {
    format!(
        "{{let__snapfit_checked:{ty};(__snapfit_checked,)=(__snapfit_unchecked,);__snapfit_checked}}"
    )
}

/// `call` awaited through `IntoFuture::into_future`, kept in a `match`
/// scrutinee so that its temporaries live across the `.await`.
pub(super) fn awaited_call(call: &str) -> String {
    format!(
        "match{call}{{__snapfit_called=>::std::future::IntoFuture::into_future(__snapfit_called).await,}}"
    )
}
