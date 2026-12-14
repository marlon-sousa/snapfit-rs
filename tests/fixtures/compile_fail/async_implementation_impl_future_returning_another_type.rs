use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub fn new() -> impl std::future::Future<Output = LocalVault> { async { LocalVault } } }
#[container]
pub struct Bank {
    #[singleton(async = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
