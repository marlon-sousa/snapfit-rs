use std::sync::Arc;
use snapfit::container;
pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault { pub fn new() -> Result<Option<RemoteVault>, std::io::Error> { Ok(Some(RemoteVault)) } }

#[container]
pub struct Bank {
    #[singleton(fallible = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
