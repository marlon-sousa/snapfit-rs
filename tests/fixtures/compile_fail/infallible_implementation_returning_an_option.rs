use std::sync::Arc;
use snapfit::container;

pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault {
    pub fn new() -> Option<RemoteVault> { Some(RemoteVault) }
}

#[container]
pub struct Bank {
    #[singleton(implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
