use std::sync::Arc;
use snapfit::container;

pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault {
    pub fn new() -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) }
}
pub struct Session;
impl Session { pub async fn new() -> Session { Session } }
pub struct Teller;
impl Teller { pub fn new(_s: Session, _v: Arc<dyn Vault>) -> Teller { Teller } }

#[container]
pub struct Bank {
    #[transient(async = true)]
    session: Session,
    #[transient(implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[transient(deps = [session, vault])]
    teller: Teller,
}
