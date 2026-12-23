use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
pub struct RemoteVaultBuilder;
impl RemoteVault { pub fn start() -> RemoteVaultBuilder { RemoteVaultBuilder } }
impl RemoteVaultBuilder { pub async fn done(self) -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) } }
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
