use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
pub struct RemoteVaultBuilder;
impl RemoteVault { pub fn builder() -> RemoteVaultBuilder { RemoteVaultBuilder } }
impl RemoteVaultBuilder { pub async fn build(self) -> LocalVault { LocalVault } }
#[container]
pub struct Bank {
    #[singleton(
        async = true,
        implementation = RemoteVault,
        build =
            builder,
    )]
    vault: Arc<dyn Vault>,
}
