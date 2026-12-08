//! Adapter: the settings of an attribute written more than once, taken out
//! before darling reads the rest, so that each is refused in snapfit's
//! words. Plays the role of its parent.

use std::collections::HashSet;

use darling::FromMeta;
use darling::ast::NestedMeta;
use darling::util::path_to_string;

use super::unreadable;
use super::unreadable_attribute::{Place, Placed, WrittenSetting};
use crate::domain::ArgumentProblem;

/// An attribute's settings, split by whether their name was written before.
pub(super) struct Repeats {
    /// The first setting of each name, and every literal, in the order written.
    pub(super) kept: Vec<WrittenSetting>,
    /// Every setting that repeats a name before it.
    pub(super) again: Vec<WrittenSetting>,
}

pub(super) fn without_repeats(written: &[WrittenSetting]) -> Repeats {
    let mut seen = HashSet::new();
    let (kept, again) = written
        .iter()
        .cloned()
        .partition(|setting| is_first_of_its_name(&mut seen, &setting.meta));
    Repeats { kept, again }
}

/// The refusals of a copy written again, read alone, each at the copy: it is
/// refused as written again, beside darling's problem with its value. A name
/// the attribute does not know is not refused again: darling's problem with
/// the first one already names it.
pub(super) fn copy_refusals<Settings: FromMeta>(
    copy: &WrittenSetting,
) -> Vec<Placed<ArgumentProblem>> {
    let name = name(&copy.meta);
    let problems: Vec<ArgumentProblem> = match Settings::from_list(std::slice::from_ref(&copy.meta))
    {
        Ok(_) => repeated(name).collect(),
        Err(err) if name.as_deref().is_some_and(|name| is_unknown(name, &err)) => Vec::new(),
        Err(err) => repeated(name).chain([unreadable(err)]).collect(),
    };
    let place = Place::Setting(copy.position);
    problems
        .into_iter()
        .map(|problem| Placed::new(place, problem))
        .collect()
}

fn repeated(name: Option<String>) -> impl Iterator<Item = ArgumentProblem> {
    name.map(ArgumentProblem::RepeatedSetting).into_iter()
}

fn is_first_of_its_name(seen: &mut HashSet<String>, setting: &NestedMeta) -> bool {
    name(setting).is_none_or(|name| seen.insert(name))
}

/// Whether darling refused the setting for its name, in the words its own
/// `unknown_field` writes, which only its private kind otherwise tells.
fn is_unknown(name: &str, err: &darling::Error) -> bool {
    err.to_string()
        .starts_with(&darling::Error::unknown_field(name).to_string())
}

/// The name a setting is written with, such as `crate` in `crate = di`, as
/// darling spells it; a literal has none.
fn name(setting: &NestedMeta) -> Option<String> {
    match setting {
        NestedMeta::Meta(meta) => Some(path_to_string(meta.path())),
        NestedMeta::Lit(_) => None,
    }
}

#[cfg(test)]
mod tests;
