use std::sync::Arc;
use snapfit::container;
pub trait Vault { fn open(&self) -> bool; }
pub struct RemoteVault;
impl RemoteVault { pub fn new() -> Self { Self } }
impl Vault for RemoteVault { fn open(&self) -> bool { true } }
pub struct Session;
impl Session { pub fn new(_v: Arc<RemoteVault>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[transient(deps = [vault])]
    session: Session,
}
