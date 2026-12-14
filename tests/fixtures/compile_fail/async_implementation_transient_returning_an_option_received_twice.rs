use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault { pub async fn new() -> Option<RemoteVault> { Some(RemoteVault) } }
pub struct Teller;
impl Teller { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
pub struct Clerk;
impl Clerk { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
#[container]
pub struct Bank {
    #[transient(
        async = true,
        implementation = RemoteVault,
    )]
    vault: Arc<dyn Vault>,
    #[transient(deps = [vault])]
    teller: Teller,
    #[transient(deps = [vault])]
    clerk: Clerk,
}
