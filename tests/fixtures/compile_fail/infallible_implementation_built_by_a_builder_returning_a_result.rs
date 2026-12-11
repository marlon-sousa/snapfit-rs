use std::sync::Arc;
use snapfit::container;

pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
pub struct RemoteVaultBuilder;
impl RemoteVault { pub fn builder() -> RemoteVaultBuilder { RemoteVaultBuilder } }
impl RemoteVaultBuilder {
    pub fn done(self) -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) }
}

#[container]
pub struct Bank {
    #[singleton(implementation = RemoteVault, build = builder(finish = done))]
    vault: Arc<dyn Vault>,
}
