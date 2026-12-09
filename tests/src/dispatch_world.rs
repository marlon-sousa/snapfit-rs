//! What the scenarios about dispatching a trait statically hold, kept apart
//! from the rest of the world.

use cucumber::Parameter;
use strum::{EnumString, IntoStaticStr};

use crate::dispatched_containers::accounts::{Accounts, Ledgers, Spare};
use crate::dispatched_containers::chosen::ChosenAccounts;
use crate::dispatched_containers::conversions::{Conversions, Convert};
use crate::dispatched_containers::ledgers::{Fake, Ledger};
use crate::dispatched_containers::respelled;
use crate::dispatched_traits::databases::{Db, Mock, MySql, Postgres};
use crate::dispatched_traits::stores::{Counting, Memory, Shelves};
use crate::dispatched_traits::written_by_a_macro::Racks;

/// A database on the list, as a scenario names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, IntoStaticStr, Parameter)]
#[strum(serialize_all = "lowercase")]
#[param(name = "database", regex = "mysql|postgres|mock")]
pub enum DatabaseKind {
    Mysql,
    Postgres,
    Mock,
}

impl DatabaseKind {
    pub fn dispatched(self) -> Db {
        match self {
            Self::Mysql => Db::of(MySql::default()),
            Self::Postgres => Db::of(Postgres::default()),
            Self::Mock => Db::of(Mock::default()),
        }
    }
}

/// A store on the list, as a scenario names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, Parameter)]
#[strum(serialize_all = "lowercase")]
#[param(name = "store", regex = "memory|counting")]
pub enum StoreKind {
    Memory,
    Counting,
}

impl StoreKind {
    pub fn dispatched(self) -> Shelves<'static> {
        match self {
            Self::Memory => Shelves::of(Memory::default()),
            Self::Counting => Shelves::of(Counting::default()),
        }
    }
}

/// A ledger field of the accounts, as a scenario names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, Parameter)]
#[strum(serialize_all = "lowercase")]
#[param(name = "ledger_field", regex = "main|backup|cache|dynamic")]
pub enum LedgerField {
    Main,
    Backup,
    Cache,
    Dynamic,
}

impl LedgerField {
    /// Where the accounts' ledger in this field answers from.
    pub fn source(self, accounts: &Accounts) -> String {
        match self {
            Self::Main => accounts.get_main().source(),
            Self::Backup => accounts.get_backup().source(),
            Self::Cache => accounts.get_cache().source(),
            Self::Dynamic => accounts.get_dynamic().source(),
        }
    }
}

/// A converter field of the conversions, as a scenario names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, Parameter)]
#[strum(serialize_all = "lowercase")]
#[param(name = "converter_field", regex = "shared|owned")]
pub enum ConverterField {
    Shared,
    Owned,
}

impl ConverterField {
    /// What the converter in this field turns `value` into.
    pub fn convert(self, conversions: &Conversions, value: u8) -> u16 {
        match self {
            Self::Shared => conversions.get_shared().convert(value),
            Self::Owned => conversions.get_owned().convert(value),
        }
    }
}

/// The extension of the dispatched ledger a test builds from, as a
/// scenario names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, Parameter)]
#[param(name = "extension", regex = "the unconditional|the conditional")]
pub enum Extension {
    #[strum(serialize = "the unconditional")]
    Unconditional,
    #[strum(serialize = "the conditional")]
    Conditional,
}

impl Extension {
    /// A ledger built from the implementation this extension lists.
    pub fn ledger(self) -> Ledgers {
        match self {
            Self::Unconditional => Ledgers::of(Fake),
            Self::Conditional => Ledgers::of(Spare),
        }
    }
}

/// Where a container writes its implementation with and without `self::`,
/// as a scenario names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, Parameter)]
#[strum(serialize_all = "snake_case")]
#[param(name = "respelled_place", regex = "through_a_macro|in_a_function")]
pub enum RespelledPlace {
    ThroughAMacro,
    InAFunction,
}

impl RespelledPlace {
    /// Where the container's field and a value built with `of` answer from.
    pub fn sources(self) -> (String, String) {
        match self {
            Self::ThroughAMacro => respelled::shelved_sources(),
            Self::InAFunction => respelled::sources_in_a_function(),
        }
    }
}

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
