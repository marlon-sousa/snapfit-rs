use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault { pub async fn new() -> Self { Self } }
pub struct Teller;
impl Teller { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
#[container]
pub struct Bank {
    #[transient(implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[transient(deps = [vault])]
    teller: Teller,
}
