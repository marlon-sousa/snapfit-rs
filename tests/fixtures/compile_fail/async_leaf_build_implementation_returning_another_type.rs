use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub async fn open() -> LocalVault { LocalVault } }
#[container(field_defaults(leaf_build = constructor(open)))]
pub struct Bank {
    #[singleton(async = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
