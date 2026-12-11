use std::sync::Arc;
use snapfit::container;

#[snapfit::static_dispatch]
pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault {
    pub fn new() -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) }
}

#[container]
#[static_dispatch_for(Vault as Vaults)]
pub struct Bank {
    #[singleton(implementation = RemoteVault)]
    vault: Arc<Vaults>,
}
