//! Error: the sentences several errors build from lists of names.

use crate::domain::declaration::StrayLifetime;
use crate::domain::names::{DependencyName, Name, NameKind};

/// "a depends on b, which depends on c, which depends on a", or "a depends
/// on itself", so that no arrow has to be read aloud.
pub(super) fn cycle_sentence(start: &DependencyName, through: &[DependencyName]) -> String {
    let Some((first, rest)) = through.split_first() else {
        return format!("{start} depends on itself");
    };
    rest.iter()
        .chain([start])
        .fold(format!("{start} depends on {first}"), add_link)
}

fn add_link(sentence: String, name: &DependencyName) -> String {
    format!("{sentence}, which depends on {name}")
}

pub(super) fn join_names<K: NameKind>(names: &[Name<K>]) -> String {
    names
        .iter()
        .map(Name::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

/// "dependency" for one name and "dependencies" for several, so that a list
/// of names is read with the word that agrees with it.
pub(super) fn dependencies_noun(names: &[DependencyName]) -> &'static str {
    match names {
        [_] => "dependency",
        _ => "dependencies",
    }
}

/// "a lifetime" for one and "lifetimes" for several.
pub(super) fn lifetimes_noun(lifetimes: &[StrayLifetime]) -> &'static str {
    match lifetimes {
        [_] => "a lifetime",
        _ => "lifetimes",
    }
}

/// "'a", "'a and '_", or "'a, '_ and 'b", each lifetime once.
pub(super) fn joined(lifetimes: &[StrayLifetime]) -> String {
    let mut words: Vec<_> = lifetimes.iter().map(ToString::to_string).collect();
    words.dedup();
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => words.concat(),
    }
}
