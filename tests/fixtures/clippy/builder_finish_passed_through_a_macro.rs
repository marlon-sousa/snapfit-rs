//! Containers written by a `macro_rules!` that passes a builder's `finish`
//! word, which the generated code checks the built value through: one async,
//! one sync whose field names its `implementation`, one async and concurrent
//! whose field names it, and one whose transient names it and is received by
//! an async transient's getter.

use std::sync::Arc;

pub trait Vault: Send + Sync {}

pub struct RemoteVault;

impl Vault for RemoteVault {}

pub struct RemoteVaultBuilder;

impl RemoteVault {
    pub fn builder() -> RemoteVaultBuilder {
        RemoteVaultBuilder
    }
}

impl RemoteVaultBuilder {
    pub fn done(self) -> RemoteVault {
        RemoteVault
    }
}

pub struct Clock;

pub struct ClockBuilder;

impl Clock {
    pub fn builder() -> ClockBuilder {
        ClockBuilder
    }
}

impl ClockBuilder {
    pub fn done(self) -> Clock {
        Clock
    }
}

pub struct Database;

impl Database {
    pub async fn connect() -> Self {
        Self
    }
}

pub struct Session;

impl Session {
    pub async fn new() -> Self {
        Self
    }
}

pub struct Teller;

impl Teller {
    pub fn new(_session: Session, _vault: Arc<dyn Vault>) -> Self {
        Self
    }
}

macro_rules! containers {
    ($finish:ident) => {
        #[snapfit::container]
        pub struct Shop {
            #[singleton(build = builder(finish = $finish))]
            clock: Arc<Clock>,

            #[singleton(async = true, build = constructor(connect))]
            db: Arc<Database>,
        }

        #[snapfit::container]
        pub struct Bank {
            #[singleton(implementation = RemoteVault, build = builder(finish = $finish))]
            vault: Arc<dyn Vault>,
        }

        #[snapfit::container(concurrent_build = true)]
        pub struct Mint {
            #[singleton(async = true, build = constructor(connect))]
            db: Arc<Database>,

            #[singleton(implementation = RemoteVault, build = builder(finish = $finish))]
            vault: Arc<dyn Vault>,
        }

        #[snapfit::container]
        pub struct Branch {
            #[transient(async = true)]
            session: Session,

            #[transient(implementation = RemoteVault, build = builder(finish = $finish))]
            spare: Arc<dyn Vault>,

            #[transient(deps = [session, spare])]
            teller: Teller,
        }
    };
}

containers!(done);

/// Opens the bank's vault.
pub fn vault() -> Arc<dyn Vault> {
    Bank::new().get_vault()
}

/// Opens the mint's vault and a branch's teller.
pub async fn teller() -> (Arc<dyn Vault>, Teller) {
    let vault = Mint::new().await.get_vault();
    let teller = Branch::new().get_teller().await;
    (vault, teller)
}
