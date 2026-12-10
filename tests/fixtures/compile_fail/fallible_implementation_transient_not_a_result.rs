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

#[container]
pub struct Bank {
    #[transient(fallible = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
