//! A bank built concurrently whose async fields name their implementations
//! in every form: a builder, a fallible `new`, a generic transient that a
//! sync transient receives, and a type with a lifetime named through an
//! alias in a module.

use std::marker::PhantomData;
use std::sync::Arc;

use snapfit::container;

pub trait Vault: Send + Sync {
    fn kind(&self) -> &'static str;
}

pub struct RemoteVault;

pub struct RemoteVaultBuilder;

impl RemoteVault {
    pub fn builder() -> RemoteVaultBuilder {
        RemoteVaultBuilder
    }
}

impl RemoteVaultBuilder {
    pub async fn build(self) -> RemoteVault {
        RemoteVault
    }
}

impl Vault for RemoteVault {
    fn kind(&self) -> &'static str {
        "remote"
    }
}

pub struct SafeVault;

impl SafeVault {
    pub async fn new() -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

impl Vault for SafeVault {
    fn kind(&self) -> &'static str {
        "safe"
    }
}

pub struct Cache<T>(PhantomData<T>);

impl<T> Cache<T> {
    pub async fn new() -> Self {
        Self(PhantomData)
    }
}

impl<T: Send + Sync> Vault for Cache<T> {
    fn kind(&self) -> &'static str {
        "cache"
    }
}

pub struct Ledger<'a> {
    pub book: &'a str,
}

impl Ledger<'_> {
    pub async fn new() -> Self {
        Self { book: "ledger" }
    }
}

impl Vault for Ledger<'static> {
    fn kind(&self) -> &'static str {
        self.book
    }
}

pub mod ledgers {
    pub type Daily = super::Ledger<'static>;
}

/// What a teller reads from every vault the bank holds.
pub struct Teller {
    pub kinds: [&'static str; 4],
}

impl Teller {
    pub fn new(
        remote: Arc<dyn Vault>,
        safe: Arc<dyn Vault>,
        cache: Arc<dyn Vault>,
        ledger: Arc<dyn Vault>,
    ) -> Self {
        Self {
            kinds: [remote.kind(), safe.kind(), cache.kind(), ledger.kind()],
        }
    }
}

#[container(concurrent_build = true)]
pub struct BankContainer {
    #[singleton(async = true, implementation = RemoteVault, build = builder)]
    remote: Arc<dyn Vault>,

    #[singleton(async = true, fallible = true, implementation = SafeVault)]
    safe: Arc<dyn Vault>,

    #[transient(async = true, implementation = Cache<u8>)]
    cache: Arc<dyn Vault>,

    #[singleton(async = true, implementation = ledgers::Daily)]
    ledger: Arc<dyn Vault>,

    #[transient(deps = [remote, safe, cache, ledger])]
    teller: Teller,
}
