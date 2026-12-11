use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
pub struct SpareVault;
impl Vault for SpareVault {}
pub struct BackupVault;
impl Vault for BackupVault {}
impl RemoteVault { pub async fn new() -> LocalVault { LocalVault } }
impl SpareVault { pub fn new() -> Self { Self } }
impl BackupVault { pub async fn new() -> Self { Self } }
#[container]
pub struct Bank {
    #[singleton(async = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[singleton(async = true, implementation = SpareVault)]
    spare: Arc<dyn Vault>,
    #[transient(async = true, fallible = true, implementation = BackupVault)]
    backup: Arc<dyn Vault>,
}
