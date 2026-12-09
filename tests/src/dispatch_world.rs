//! What the scenarios about dispatching a trait statically hold, kept apart
//! from the rest of the world.

use crate::dispatched_containers::accounts::Accounts;
use crate::dispatched_containers::chosen::ChosenAccounts;
use crate::dispatched_containers::conversions::Conversions;
use crate::dispatched_traits::databases::Db;
use crate::dispatched_traits::stores::Shelves;
use crate::dispatched_traits::written_by_a_macro::Racks;

mod parameters;

pub use parameters::{
    ConverterField, DatabaseKind, Extension, LedgerField, RespelledPlace, StoreKind,
};

#[derive(Default)]
pub struct DispatchRuns {
    pub database: Option<Db>,
    pub shelves: Option<Shelves<'static>>,
    /// What the last put of an item answered.
    pub put: Option<usize>,
    pub rack: Option<Racks>,
    pub accounts: Option<Accounts>,
    pub conversions: Option<Conversions>,
    pub chosen: Option<ChosenAccounts>,
    /// What a dispatched lamp answered when it shone.
    pub shone: Option<&'static str>,
    /// What a dispatched lamp answered when it glowed.
    pub glowed: Option<u32>,
}

impl DispatchRuns {
    pub fn database(&self) -> &Db {
        self.database
            .as_ref()
            .expect("a dispatched database must be made in a Given step")
    }

    pub fn rack(&self) -> &Racks {
        self.rack
            .as_ref()
            .expect("a dispatched rack must be made in a Given step")
    }

    pub fn accounts(&self) -> &Accounts {
        self.accounts
            .as_ref()
            .expect("the Accounts container must be built in a Given step")
    }

    pub fn conversions(&self) -> &Conversions {
        self.conversions
            .as_ref()
            .expect("the Conversions container must be built in a Given step")
    }

    pub fn chosen(&self) -> &ChosenAccounts {
        self.chosen
            .as_ref()
            .expect("the ChosenAccounts container must be built in a Given step")
    }

    pub fn database_mut(&mut self) -> &mut Db {
        self.database
            .as_mut()
            .expect("a dispatched database must be made in a Given step")
    }
}
