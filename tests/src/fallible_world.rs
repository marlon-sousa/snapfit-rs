//! What the scenarios about fallible fields built, kept apart from the rest of the world.

use cucumber::Parameter;
use snapfit::{BuildError, FallibleContainer};
use strum::EnumString;

use crate::fallible_containers::till::written_by_a_macro::{WholeTill, WordTill};
use crate::fallible_containers::{opening, outage, till};

#[derive(Default)]
pub struct FallibleRuns {
    shop: Option<opening::Shop>,
    till: Option<till::Till>,
    failure: Option<BuildError>,
    events: Vec<&'static str>,
    passed: Option<PassedTills>,
}

/// How a `macro_rules!` is passed a till's fallible ledger, as a scenario
/// names it.
#[derive(Debug, Clone, Copy, EnumString, Parameter)]
#[param(name = "till_form", regex = "the whole struct|the fallible word")]
pub enum TillForm {
    #[strum(serialize = "the whole struct")]
    WholeStruct,
    #[strum(serialize = "the fallible word")]
    FallibleWord,
}

/// How many entries the ledger of each till a `macro_rules!` writes holds.
#[derive(Debug, Clone, Copy)]
struct PassedTills {
    whole_struct: u32,
    fallible_word: u32,
}

/// Builds any container that can fail, through the trait it implements.
fn try_build<C: FallibleContainer>() -> Result<C, BuildError> {
    C::try_new()
}

impl FallibleRuns {
    pub fn open_shop(&mut self) {
        self.shop = Some(
            try_build::<opening::Shop>()
                .expect("every field of the opening shop builds without an error"),
        );
    }

    pub fn shop(&self) -> &opening::Shop {
        self.shop
            .as_ref()
            .expect("the shop must be opened before Then assertions")
    }

    pub fn open_till(&mut self) {
        self.till =
            Some(try_build::<till::Till>().expect("the till's ledger builds without an error"));
    }

    pub fn till(&self) -> &till::Till {
        self.till
            .as_ref()
            .expect("the till must be opened before Then assertions")
    }

    pub fn open_storefront(&mut self) {
        outage::take_events();
        self.failure = outage::Storefront::try_new().err();
        self.events = outage::take_events();
    }

    pub fn failure(&self) -> &BuildError {
        self.failure
            .as_ref()
            .expect("the storefront must have failed to open before Then assertions")
    }

    pub fn events(&self) -> &[&'static str] {
        &self.events
    }

    pub fn open_macro_tills(&mut self) {
        let whole = try_build::<WholeTill>().expect("the whole till's ledger builds");
        let word = try_build::<WordTill>().expect("the word till's ledger builds");
        self.passed = Some(PassedTills {
            whole_struct: whole.get_ledger().entries,
            fallible_word: word.get_ledger().entries,
        });
    }

    pub fn passed_ledger_entries(&self, form: TillForm) -> u32 {
        let passed = self
            .passed
            .expect("the tills a macro_rules! writes must be opened before Then assertions");
        match form {
            TillForm::WholeStruct => passed.whole_struct,
            TillForm::FallibleWord => passed.fallible_word,
        }
    }
}
