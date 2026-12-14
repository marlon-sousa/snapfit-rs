use std::sync::Arc;
use snapfit::container;

pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault {
    pub fn open() -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) }
}

#[container]
pub struct Bank {
    #[singleton(implementation = RemoteVault, build = constructor(open))]
    vault: Arc<dyn Vault>,
}
