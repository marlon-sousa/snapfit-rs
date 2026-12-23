//! Adapter: the settings of an attribute written more than once, taken out
//! before darling reads the rest, so that each is refused in snapfit's
//! words. Plays the role of its parent.

use std::collections::HashSet;

use darling::FromMeta;
use darling::ast::NestedMeta;
use darling::util::path_to_string;
use itertools::Itertools;

use super::unreadable;
use super::unreadable_attribute::{Placed, WrittenSetting};
use crate::domain::ArgumentProblem;
use crate::domain::SettingPosition;

/// An attribute's settings, split by whether their name was written before.
#[derive(Default)]
pub(in crate::adapters::inbound) struct Repeats {
    /// The first setting that reads of each name, and every literal, in the
    /// order written.
    pub(in crate::adapters::inbound) kept: Vec<WrittenSetting>,
    /// Every setting that repeats a name before it.
    pub(in crate::adapters::inbound) again: Vec<WrittenSetting>,
    /// The path of every setting refused in its shape that repeats a name
    /// before it, and of every setting kept whose name only settings refused
    /// in their shape wrote before it, at it.
    pub(in crate::adapters::inbound) named_again: Vec<Placed<syn::Path>>,
}

/// The settings `written`, split by whether their name was written before,
/// by them or by the settings refused in their shape, whose paths `shapes`
/// gives at their places.
pub(in crate::adapters::inbound) fn without_repeats(
    written: &[WrittenSetting],
    shapes: &[Placed<syn::Path>],
) -> Repeats {
    let in_order = written
        .iter()
        .map(InOrder::Setting)
        .merge_by(shapes.iter().map(InOrder::Shape), InOrder::is_before);
    in_order.fold(Split::default(), Split::with).repeats
}

/// A setting as written, or the path of one refused in its shape.
enum InOrder<'a> {
    Setting(&'a WrittenSetting),
    Shape(&'a Placed<syn::Path>),
}

impl InOrder<'_> {
    fn is_before(&self, other: &Self) -> bool {
        self.position() <= other.position()
    }

    fn position(&self) -> Option<SettingPosition> {
        match self {
            Self::Setting(setting) => setting.place.position(),
            Self::Shape(shape) => shape.place.position(),
        }
    }
}

/// The settings split so far, the names written so far, and those written
/// by a setting that reads.
#[derive(Default)]
struct Split {
    seen: HashSet<String>,
    read: HashSet<String>,
    repeats: Repeats,
}

impl Split {
    fn with(mut self, written: InOrder<'_>) -> Self {
        match written {
            InOrder::Setting(setting) => self.with_setting(setting),
            InOrder::Shape(shape) => self.with_shape(shape),
        }
        self
    }

    /// A setting that reads: written again after another that reads, or
    /// kept, and named again when only settings refused in their shape
    /// wrote its name before.
    fn with_setting(&mut self, setting: &WrittenSetting) {
        let NestedMeta::Meta(meta) = &setting.value else {
            return self.repeats.kept.push(setting.clone());
        };
        let name = path_to_string(meta.path());
        if !self.read.insert(name.clone()) {
            return self.repeats.again.push(setting.clone());
        }
        self.repeats.kept.push(setting.clone());
        if !self.seen.insert(name) {
            let path = Placed::new(setting.place, meta.path().clone());
            self.repeats.named_again.push(path);
        }
    }

    fn with_shape(&mut self, shape: &Placed<syn::Path>) {
        if !self.seen.insert(path_to_string(&shape.value)) {
            self.repeats.named_again.push(shape.clone());
        }
    }
}

/// The refusal of a setting named again beside one refused in its shape, at
/// it, as written again; a name the attribute does not know is left to
/// darling's problem with the setting that reads, or to the shape's refusal.
pub(super) fn named_again_refusal<Settings: FromMeta>(
    shape: &Placed<syn::Path>,
) -> Option<Placed<ArgumentProblem>> {
    let name = path_to_string(&shape.value);
    let alone = NestedMeta::Meta(syn::Meta::Path(shape.value.clone()));
    match Settings::from_list(&[alone]) {
        Err(err) if is_unknown(&name, &err) => None,
        _ => Some(Placed::new(
            shape.place,
            ArgumentProblem::RepeatedSetting(name),
        )),
    }
}

/// The refusals of a copy written again, read alone, each at the copy: it is
/// refused as written again, beside darling's problem with its value. A name
/// the attribute does not know is not refused again: darling's problem with
/// the first one already names it.
pub(super) fn copy_refusals<Settings: FromMeta>(
    copy: &WrittenSetting,
) -> Vec<Placed<ArgumentProblem>> {
    let name = name(&copy.value);
    let problems: Vec<ArgumentProblem> =
        match Settings::from_list(std::slice::from_ref(&copy.value)) {
            Ok(_) => repeated(name).collect(),
            Err(err) if name.as_deref().is_some_and(|name| is_unknown(name, &err)) => Vec::new(),
            Err(err) => repeated(name).chain([unreadable(err)]).collect(),
        };
    let place = copy.place;
    problems
        .into_iter()
        .map(|problem| Placed::new(place, problem))
        .collect()
}

fn repeated(name: Option<String>) -> impl Iterator<Item = ArgumentProblem> {
    name.map(ArgumentProblem::RepeatedSetting).into_iter()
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
