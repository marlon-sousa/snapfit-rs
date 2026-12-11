use std::sync::Arc;
use snapfit::container;

pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault {
    pub fn new() -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) }
}
pub struct LocalVault;
impl Vault for LocalVault {}
impl LocalVault {
    pub fn new() -> Option<LocalVault> { Some(LocalVault) }
}
pub struct SpareVault;
impl Vault for SpareVault {}
impl SpareVault {
    pub fn open() -> Result<SpareVault, String> { Ok(SpareVault) }
}

#[container]
pub struct Bank {
    #[singleton(implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[singleton(implementation = LocalVault)]
    local: Arc<dyn Vault>,
    #[transient(implementation = SpareVault, build = constructor(open))]
    spare: Arc<dyn Vault>,
    #[singleton(implementation = RemoteVault)]
    other: Arc<dyn Vault>,
}
