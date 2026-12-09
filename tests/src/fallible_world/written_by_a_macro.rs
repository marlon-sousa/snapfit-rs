//! What the tills a `macro_rules!` writes from the tokens it is passed built,
//! by the form they were passed in.

use cucumber::Parameter;
use strum::EnumString;

use super::{FallibleRuns, try_build};
use crate::fallible_containers::till::written_by_a_macro::{WholeTill, WordTill};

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
pub(super) struct PassedTills {
    whole_struct: u32,
    fallible_word: u32,
}

impl FallibleRuns {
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
