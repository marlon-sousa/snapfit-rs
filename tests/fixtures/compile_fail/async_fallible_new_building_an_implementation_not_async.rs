use std::sync::Arc;
use snapfit::container;

pub trait Vault {}

pub struct RemoteVault;

impl Vault for RemoteVault {}

impl RemoteVault {
    pub async fn new() -> Result<Self, String> {
        Ok(Self)
    }
}

#[container]
pub struct Bank {
    #[singleton(fallible = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
