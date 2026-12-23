use std::sync::Arc;
use snapfit::container;

#[snapfit::static_dispatch]
pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault {
    pub fn new() -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) }
}
pub struct Teller;
impl Teller { pub fn new(_v: Arc<Vaults>) -> Teller { Teller } }
pub struct Clerk;
impl Clerk { pub async fn new(_v: Arc<Vaults>) -> Clerk { Clerk } }

#[container]
#[static_dispatch_for(Vault as Vaults)]
pub struct Bank {
    #[transient(implementation = RemoteVault)]
    vault: Arc<Vaults>,
    #[transient(deps = [vault])]
    teller: Teller,
    #[transient(async = true, deps = [vault])]
    clerk: Clerk,
}
