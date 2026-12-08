//! A desk whose reader is a transient trait object, built afresh from the
//! implementation it names for every get, and for its ledger through the
//! reader's provider.

use std::sync::Arc;

use snapfit::container;

use super::readers::{DiskReader, Reader};

/// Built once, it opens a new reader through its provider for every entry.
pub struct Ledger {
    readers: TransientDeskReaderProvider,
}

impl Ledger {
    pub fn new(readers: TransientDeskReaderProvider) -> Self {
        Self { readers }
    }

    pub fn open(&self) -> Arc<dyn Reader> {
        self.readers.get()
    }
}

#[container]
pub struct TransientDesk {
    #[transient(implementation = DiskReader)]
    reader: Arc<dyn Reader>,

    #[singleton(deps = [reader])]
    ledger: Arc<Ledger>,
}
