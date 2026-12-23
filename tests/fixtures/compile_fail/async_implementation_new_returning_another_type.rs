use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub async fn new() -> LocalVault { LocalVault } }
#[container]
pub struct Bank {
    #[singleton(async = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
