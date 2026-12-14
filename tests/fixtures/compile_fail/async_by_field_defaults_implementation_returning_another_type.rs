use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub async fn new() -> LocalVault { LocalVault } }
#[container(field_defaults(async = true))]
pub struct Bank {
    #[singleton(implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
}
