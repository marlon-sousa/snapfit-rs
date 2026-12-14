//! Test support: the destructuring assignment that checks a value, as the
//! tests of several kinds of field expect it.

/// `value`, checked to be `ty`, as a function that is no `async fn` checks
/// the value of a field that names its `implementation`.
pub(super) fn assignment_checked(value: &str, ty: &str) -> String {
    format!("{{let__snapfit_unchecked={value};{}}}", assigned(ty))
}

/// The block that checks `__snapfit_unchecked` to be `ty` by a destructuring
/// assignment, which rustc 1.97 and 1.85 suggest no `.expect`
/// for.
pub(super) fn assigned(ty: &str) -> String {
    format!(
        "{{let__snapfit_checked:{ty};(__snapfit_checked,)=(__snapfit_unchecked,);__snapfit_checked}}"
    )
}
