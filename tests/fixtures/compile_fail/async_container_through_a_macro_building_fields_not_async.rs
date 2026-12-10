use std::sync::Arc;
use snapfit::container;

pub trait Vault {}

pub struct RemoteVault;

impl Vault for RemoteVault {}

impl RemoteVault {
    pub fn new() -> Self {
        Self
    }
}

pub struct Clock;

impl Clock {
    pub async fn new() -> Self {
        Self
    }
}

pub struct Database;

impl Database {
    pub async fn connect() -> Self {
        Self
    }
}

macro_rules! bank {
    ($clock:ty, $vault:ty) => {
        #[container]
        pub struct Bank {
            #[singleton]
            clock: Arc<$clock>,
            #[singleton(fallible = true, implementation = $vault)]
            vault: Arc<dyn Vault>,
            #[singleton(async = true, build = constructor(connect))]
            db: Arc<Database>,
        }
    };
}

bank!(Clock, RemoteVault);
