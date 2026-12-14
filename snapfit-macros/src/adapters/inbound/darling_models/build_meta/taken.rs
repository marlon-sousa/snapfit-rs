//! Adapter: which builds each build setting takes. Plays the role of its
//! parent.

use super::{BuildMeta, BuildWord, BuilderSettings, FunctionNameMeta};
use crate::domain::BuildSetting;

impl BuildMeta {
    /// Whether `setting` takes this build, such as `build = factory`, but
    /// not `leaf_build = factory`, nor a `builder(...)` with a setting it
    /// refuses.
    pub(in crate::adapters::inbound) fn is_taken_by(&self, setting: BuildSetting) -> bool {
        match (setting, self) {
            (BuildSetting::Build, Self::Builder { settings, .. }) => {
                BuilderSettings::read(settings).refused.is_empty()
            }
            (BuildSetting::Build, _) => matches!(
                self,
                Self::Word {
                    word: BuildWord::Default | BuildWord::Factory | BuildWord::Builder,
                    ..
                } | Self::Constructor(FunctionNameMeta::Bare(_))
            ),
            (BuildSetting::LeafBuild, _) => matches!(
                self,
                Self::Word {
                    word: BuildWord::Default,
                    ..
                } | Self::Constructor(FunctionNameMeta::Bare(_))
            ),
        }
    }
}
