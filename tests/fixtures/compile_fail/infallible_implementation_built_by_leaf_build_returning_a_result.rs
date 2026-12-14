use std::sync::Arc;
use snapfit::container;
pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault { pub fn open() -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) } }

#[container(field_defaults(leaf_build = constructor(open)))]
pub struct Bank {
    #[singleton(implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
