use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault { pub async fn new() -> impl std::future::Future<Output = RemoteVault> { async { RemoteVault } } }
#[container]
pub struct Bank {
    #[singleton(async = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
