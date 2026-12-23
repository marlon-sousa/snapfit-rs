//! Error: a setting's value written in a shape the setting does not take,
//! such as in brackets where it takes its value after `=`, which syn or
//! darling would refuse in their own words. Plays the role of its parent.

use derive_more::Display;
use strum::EnumString;

use super::{Enclosed, Enclosure};
use crate::domain::Lifecycle;

#[derive(Debug, Clone, PartialEq, Eq, Display)]
pub(crate) enum ShapeProblem {
    /// `crate(...)`, `crate[...]` or `crate{...}`, with the path the
    /// brackets hold, when they hold one, as written.
    #[display(
        "crate takes the path snapfit is reached through after '=', not in {enclosure}; write {}",
        runtime_path_after_equals(suggested.as_deref())
    )]
    RuntimePathEnclosed {
        enclosure: Enclosure,
        suggested: Option<String>,
    },
    /// `introspection(...)`, `introspection[...]` or `introspection{...}`
    /// holding anything but `true`, which is refused as planned instead.
    #[display(
        "introspection takes its value after '=', not in {_0}; write introspection = false, or leave introspection out"
    )]
    IntrospectionEnclosed(Enclosure),
    /// `parent = ...` with a value other than a path, as written, such as
    /// `3`.
    #[display(
        "parent takes the path of the parent container, not {_0}; #[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
    )]
    ParentNotAPath(String),
    /// A setting followed by brackets and then by `=` and a value, such as
    /// `context[Config] = Config`: the setting's word as written, the
    /// brackets with what they hold, and the value after `=`.
    #[display(
        "'{setting}{enclosed} = {value}' writes its value both in {} and after an equals sign; write it once, after the equals sign",
        enclosed.enclosure
    )]
    EnclosedAndAssigned {
        setting: String,
        enclosed: Enclosed,
        value: String,
    },
    /// A setting followed by brackets and then by `=` with nothing after
    /// it, such as `fallible{true} =`.
    #[display(
        "'{setting}{enclosed} =' writes its value in {} and nothing after its equals sign; write the value after the equals sign",
        enclosed.enclosure
    )]
    EnclosedBeforeNothing { setting: String, enclosed: Enclosed },
    /// `field_defaults` followed by brackets and then by `=` and a value:
    /// the one setting whose value goes in parentheses.
    #[display(
        "'field_defaults{enclosed} = {value}' writes field_defaults both in {} and after an equals sign; write its settings once, in parentheses, such as field_defaults(fallible = true)",
        enclosed.enclosure
    )]
    DefaultsAssigned { enclosed: Enclosed, value: String },
    /// `field_defaults` followed by brackets and then by `=` with nothing
    /// after it.
    #[display(
        "'field_defaults{enclosed} =' writes field_defaults in {} and nothing after its equals sign; write its settings once, in parentheses, such as field_defaults(fallible = true)",
        enclosed.enclosure
    )]
    DefaultsBeforeNothing { enclosed: Enclosed },
    /// `leaf_build` in a shape snapfit names, written in the container's
    /// own arguments rather than in `field_defaults(...)`.
    #[display(
        "#[container(...)] takes leaf_build only inside field_defaults; write it there, such as field_defaults(leaf_build = constructor(open))"
    )]
    LeafBuildOutsideDefaults,
    /// A setting in a shape snapfit names, written where it is not taken,
    /// such as `build` inside `field_defaults(...)`: its word, and where.
    #[display("{list} takes no setting {setting}; leave it out")]
    NotTaken {
        setting: ListedSetting,
        list: SettingList,
    },
    /// `build = <word>{...}`: what the braces hold, as written, and the
    /// build in parentheses, when the setting takes it.
    #[display(
        "'{setting} = {word}{{{value}}}' writes what {word} takes in braces; write {}",
        build_in_parentheses(*setting, suggested.as_deref())
    )]
    BuildInBraces {
        setting: BuildSetting,
        word: BracedWord,
        value: String,
        suggested: Option<String>,
    },
    /// `build = <word>{...}` with a word that names no way of building,
    /// as written, and what the braces hold.
    #[display(
        "'{setting} = {word}{{{value}}}' is not a way of building; write {}",
        setting.every_way()
    )]
    NoBuildInBraces {
        setting: BuildSetting,
        word: String,
        value: String,
    },
}

/// A setting that says how to build a field.
#[derive(EnumString, Debug, Clone, Copy, PartialEq, Eq, Display)]
#[strum(serialize_all = "snake_case")]
#[display(rename_all = "snake_case")]
pub(crate) enum BuildSetting {
    Build,
    LeafBuild,
}

impl BuildSetting {
    /// Every value the setting takes.
    pub(crate) fn every_way(self) -> &'static str {
        match self {
            Self::Build => {
                "build = default, build = factory, build = builder, or build = constructor(connect)"
            }
            Self::LeafBuild => "leaf_build = default, or leaf_build = constructor(open)",
        }
    }

    /// Whether `list` takes this setting: `build` on a field, and
    /// `leaf_build` in `field_defaults(...)`.
    pub(crate) fn is_taken_in(self, list: SettingList) -> bool {
        matches!(
            (self, list),
            (Self::Build, SettingList::Field(_)) | (Self::LeafBuild, SettingList::FieldDefaults)
        )
    }
}

/// A setting only some lists take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
pub(crate) enum ListedSetting {
    #[display("{_0}")]
    Build(BuildSetting),
    #[display("field_defaults")]
    FieldDefaults,
}

/// The settings an attribute or a list holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
pub(crate) enum SettingList {
    /// A field's attribute, `#[singleton(...)]` or `#[transient(...)]`.
    #[display("a field's attribute")]
    Field(Lifecycle),
    #[display("field_defaults")]
    FieldDefaults,
    #[display("#[container(...)]")]
    Container,
}

/// A build word that takes what follows it in parentheses.
#[derive(EnumString, Debug, Clone, Copy, PartialEq, Eq, Display)]
#[strum(serialize_all = "snake_case")]
#[display(rename_all = "snake_case")]
pub(crate) enum BracedWord {
    Builder,
    Constructor,
}

/// The build in parentheses, or every way the setting takes.
fn build_in_parentheses(setting: BuildSetting, suggested: Option<&str>) -> String {
    match suggested {
        Some(build) => format!("it in parentheses: {setting} = {build}"),
        None => setting.every_way().to_owned(),
    }
}

/// `crate = ` with the path written, or an example of one.
fn runtime_path_after_equals(suggested: Option<&str>) -> String {
    match suggested {
        Some(path) => format!("crate = {path}"),
        None => "it after an equals sign, such as crate = snapfit".to_owned(),
    }
}
