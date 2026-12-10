use std::sync::Arc;
use snapfit::container;

pub trait Vault {}

pub struct RemoteVault;

impl Vault for RemoteVault {}

impl RemoteVault {
    pub async fn new() -> Self {
        Self
    }
}

#[container]
pub struct Bank {
    #[transient(implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
