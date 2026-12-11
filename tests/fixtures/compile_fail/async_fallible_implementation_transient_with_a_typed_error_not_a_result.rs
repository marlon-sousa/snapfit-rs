use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub async fn new() -> Self { Self } }
#[container]
pub struct Bank {
    #[transient(async = true, fallible = true, error = std::io::Error, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
