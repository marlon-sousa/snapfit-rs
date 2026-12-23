//! Error: a setting whose name the list it is written in does not have,
//! with the setting it may be meant as, or every setting that list has.
//! Plays the role of its parent.

use std::cmp::Ordering;

use derive_more::Display;
use derive_new::new;

use super::super::sentences::joined;
use super::SettingList;
use crate::domain::Lifecycle;

#[cfg(test)]
mod tests;

/// How alike two names are, from 0 to 1, for one to be offered for the
/// other.
const ALIKE: f64 = 0.8;

/// The setting's name, without `r#`, and the list it is written in.
#[derive(new, Debug, Clone, PartialEq, Eq, Display)]
#[display("{} has no setting '{name}'; {}", holder(*list), self.instead())]
pub(crate) struct UnknownSetting {
    #[new(into)]
    name: String,
    list: SettingList,
}

impl UnknownSetting {
    /// The setting the name may be meant as, or every setting to choose from.
    fn instead(&self) -> String {
        match self.closest() {
            Some(setting) => format!("did you mean {setting}?"),
            None => format!("its settings are {}", joined(offered(self.list))),
        }
    }

    /// The offered setting whose name is most like this one, when any is
    /// alike enough.
    fn closest(&self) -> Option<OfferedSetting> {
        offered(self.list)
            .iter()
            .copied()
            .filter(|setting| self.is_like(*setting))
            .max_by(|one, other| self.by_likeness(*one, *other))
    }

    fn is_like(&self, setting: OfferedSetting) -> bool {
        self.likeness(setting) > ALIKE
    }

    fn by_likeness(&self, one: OfferedSetting, other: OfferedSetting) -> Ordering {
        self.likeness(one).total_cmp(&self.likeness(other))
    }

    fn likeness(&self, setting: OfferedSetting) -> f64 {
        strsim::jaro_winkler(&self.name, &setting.to_string())
    }
}

/// A setting snapfit offers in place of one it does not know: one that
/// works where it is offered, never a planned one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
#[display(rename_all = "snake_case")]
enum OfferedSetting {
    Crate,
    ConcurrentBuild,
    FieldDefaults,
    LeafBuild,
    Deps,
    Build,
    Implementation,
    Implementations,
    Async,
    Fallible,
    Context,
    Error,
}

/// What has the settings of `list`, as a message calls it.
fn holder(list: SettingList) -> String {
    match list {
        SettingList::Container => "the container".to_owned(),
        SettingList::FieldDefaults => "field_defaults".to_owned(),
        SettingList::Field(lifecycle) => format!("#[{lifecycle}]"),
    }
}

/// The settings that work in `list`: not `parent` or `introspection`,
/// which are planned, and for a singleton neither `context`, which only a
/// transient has, nor `error`, which is planned there.
fn offered(list: SettingList) -> &'static [OfferedSetting] {
    use OfferedSetting::{
        Async, Build, ConcurrentBuild, Context, Crate, Deps, Error, Fallible, FieldDefaults,
        Implementation, Implementations, LeafBuild,
    };
    match list {
        SettingList::Container => &[Crate, ConcurrentBuild, FieldDefaults],
        SettingList::FieldDefaults => &[LeafBuild, Async, Fallible],
        SettingList::Field(Lifecycle::Singleton) => &[
            Deps,
            Build,
            Implementation,
            Implementations,
            Async,
            Fallible,
        ],
        SettingList::Field(Lifecycle::Transient) => &[
            Deps,
            Build,
            Implementation,
            Implementations,
            Async,
            Fallible,
            Context,
            Error,
        ],
    }
}
