use std::sync::Arc;
use snapfit::container;
pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
pub struct RemoteVaultBuilder;
impl RemoteVault { pub fn builder() -> RemoteVaultBuilder { RemoteVaultBuilder } }
impl RemoteVaultBuilder { pub fn build(self) -> Result<RemoteVault, String> { Ok(RemoteVault) } }

#[container]
pub struct Bank {
    #[singleton(implementation = RemoteVault, build = builder)]
    vault: Arc<dyn Vault>,
}
