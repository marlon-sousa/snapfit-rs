use std::sync::Arc;
use snapfit::container;
#[snapfit::static_dispatch]
pub trait Vault { fn id(&self) -> u8; }
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault { fn id(&self) -> u8 { 1 } }
impl Vault for LocalVault { fn id(&self) -> u8 { 2 } }
impl RemoteVault { pub async fn new() -> LocalVault { LocalVault } }
impl LocalVault { pub fn new() -> Self { Self } }
#[container]
#[static_dispatch_for(Vault as Vaults)]
pub struct Bank {
    #[singleton(async = true, implementation = RemoteVault)]
    vault: Arc<Vaults>,
    #[singleton(implementation = LocalVault)]
    spare: Arc<Vaults>,
}
