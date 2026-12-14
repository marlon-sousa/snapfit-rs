use std::sync::Arc;
use snapfit::container;

pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault {
    pub fn new() -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) }
}
pub struct Teller;
impl Teller { pub fn new(_v: Arc<dyn Vault>) -> Teller { Teller } }
pub struct Clerk;
impl Clerk { pub fn new(_v: Arc<dyn Vault>) -> Clerk { Clerk } }
pub struct Branch;
impl Branch { pub fn new(_t: Teller, _c: Clerk) -> Branch { Branch } }

#[container]
pub struct Bank {
    #[transient(implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[transient(deps = [vault])]
    teller: Teller,
    #[transient(deps = [vault])]
    clerk: Clerk,
    #[transient(deps = [teller, clerk])]
    branch: Branch,
}
