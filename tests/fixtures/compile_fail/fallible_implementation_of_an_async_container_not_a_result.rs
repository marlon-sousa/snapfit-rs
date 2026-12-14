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

pub struct Database;

impl Database {
    pub async fn connect() -> Self {
        Self
    }
}

#[container]
pub struct Bank {
    #[singleton(fallible = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[singleton(async = true, build = constructor(connect))]
    db: Arc<Database>,
}
