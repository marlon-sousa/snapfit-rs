//! Policy: what each setting of `#[snapfit::static_dispatch]` must be. Plays
//! the role of its parent.

use derive_new::new;

use crate::domain::{
    ArgumentProblem, DispatchArguments, DispatchProblem, DispatchSetting, DomainError, Feature,
    FeatureProblem, RuntimeValue, SettingPosition, SettingProblem,
};

#[cfg(test)]
mod tests;

/// The refusal of each setting the attribute was given, at that setting:
/// `remote` is planned, `crate` takes a path, once, and nothing else is
/// taken.
pub(crate) fn arguments_refusals(arguments: &DispatchArguments) -> Vec<DomainError> {
    arguments
        .settings
        .iter()
        .scan(CrateSeen::No, with_repetition)
        .enumerate()
        .flat_map(setting_refusals)
        .collect()
}

/// Whether a `crate` was read among the settings before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CrateSeen {
    No,
    Yes,
}

/// Whether a setting is a `crate` written after another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Repetition {
    Not,
    Repeated,
}

/// A setting, with whether it repeats a `crate` read before it.
#[derive(new)]
struct SeenSetting<'a> {
    setting: &'a DispatchSetting,
    repetition: Repetition,
}

/// `setting` with whether it repeats a `crate` read before it.
fn with_repetition<'a>(
    seen: &mut CrateSeen,
    setting: &'a DispatchSetting,
) -> Option<SeenSetting<'a>> {
    let repetition = match (setting, *seen) {
        (DispatchSetting::Runtime(_), CrateSeen::Yes) => Repetition::Repeated,
        _ => Repetition::Not,
    };
    if setting.is_runtime() {
        *seen = CrateSeen::Yes;
    }
    Some(SeenSetting::new(setting, repetition))
}

fn setting_refusals((index, seen): (usize, SeenSetting<'_>)) -> Vec<DomainError> {
    let position = SettingPosition::new(index);
    let SeenSetting {
        setting,
        repetition,
    } = seen;
    setting_problems(setting, repetition)
        .into_iter()
        .map(|problem| setting_error(position, problem))
        .collect()
}

/// What is wrong with one setting. A `crate` after another one is written
/// more than once, whatever else is wrong with it.
fn setting_problems(setting: &DispatchSetting, repetition: Repetition) -> Vec<SettingProblem> {
    match setting {
        DispatchSetting::Remote => vec![SettingProblem::Planned(
            FeatureProblem::NotYetImplemented(Feature::RemoteStaticDispatch),
        )],
        DispatchSetting::Other => vec![SettingProblem::Unknown],
        DispatchSetting::Runtime(value) => runtime_problem(value)
            .into_iter()
            .chain((repetition == Repetition::Repeated).then(repeated_runtime_path))
            .map(SettingProblem::Runtime)
            .collect(),
    }
}

/// The problem of what `crate = ...` was given, in the container's words.
fn runtime_problem(value: &RuntimeValue) -> Option<ArgumentProblem> {
    match value {
        RuntimeValue::Path => None,
        RuntimeValue::Quoted(text) => Some(ArgumentProblem::QuotedRuntimePath(text.clone())),
        RuntimeValue::NotAPath(text) => Some(ArgumentProblem::NotARuntimePath(text.clone())),
        RuntimeValue::Bare => Some(ArgumentProblem::BareRuntimePath),
    }
}

/// A second `crate`, in the words `#[container]` gives it.
fn repeated_runtime_path() -> ArgumentProblem {
    ArgumentProblem::RepeatedSetting("crate".to_owned())
}

fn setting_error(position: SettingPosition, problem: SettingProblem) -> DomainError {
    DispatchProblem::Setting { position, problem }.into()
}
