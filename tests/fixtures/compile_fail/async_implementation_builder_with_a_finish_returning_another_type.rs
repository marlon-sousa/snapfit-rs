use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
pub struct RemoteVaultBuilder;
impl RemoteVault { pub fn start() -> RemoteVaultBuilder { RemoteVaultBuilder } }
impl RemoteVaultBuilder { pub async fn done(self) -> LocalVault { LocalVault } }
#[container]
pub struct Bank {
    #[singleton(
        async = true,
        implementation = RemoteVault,
        build = builder(
            start = start,
            finish = done,
        ),
    )]
    vault: Arc<dyn Vault>,
}
