//! What the desks whose readers are built from their implementation in every
//! way read from, and the error of the desk whose reader cannot be built.

use cucumber::Parameter;
use snapfit::BuildError;
use strum::EnumString;

use super::SwapRuns;
use crate::swap_containers::built_desks::{BuiltDesk, LeafDesk, LockedDesk};

/// A reader of the built desks, by the way it was built, as a scenario names it.
#[derive(Debug, Clone, Copy, EnumString, Parameter)]
#[strum(serialize_all = "lowercase")]
#[param(name = "built_reader", regex = "opened|defaulted|built|checked|leaf")]
pub enum BuiltReader {
    Opened,
    Defaulted,
    Built,
    Checked,
    Leaf,
}

/// What each reader of the built desks reads from.
#[derive(Debug, Clone, Copy)]
struct BuiltSources {
    opened: &'static str,
    defaulted: &'static str,
    built: &'static str,
    checked: &'static str,
    leaf: &'static str,
}

#[derive(Debug)]
pub(super) struct BuiltReads {
    sources: BuiltSources,
    locked: BuildError,
}

impl SwapRuns {
    pub fn open_built_desks(&mut self) {
        let desk = BuiltDesk::try_new()
            .unwrap_or_else(|error| panic!("the built desk did not open: {error}"));
        let locked = LockedDesk::try_new()
            .err()
            .expect("the locked desk must fail to open");
        self.built = Some(BuiltReads {
            sources: BuiltSources {
                opened: desk.get_opened().source(),
                defaulted: desk.get_defaulted().source(),
                built: desk.get_built().source(),
                checked: desk.get_checked().source(),
                leaf: LeafDesk::new().get_reader().source(),
            },
            locked,
        });
    }

    fn built(&self) -> &BuiltReads {
        self.built
            .as_ref()
            .expect("the built desks must be opened before Then assertions")
    }

    pub fn built_source(&self, reader: BuiltReader) -> &'static str {
        let sources = self.built().sources;
        match reader {
            BuiltReader::Opened => sources.opened,
            BuiltReader::Defaulted => sources.defaulted,
            BuiltReader::Built => sources.built,
            BuiltReader::Checked => sources.checked,
            BuiltReader::Leaf => sources.leaf,
        }
    }

    pub fn locked(&self) -> &BuildError {
        &self.built().locked
    }
}
