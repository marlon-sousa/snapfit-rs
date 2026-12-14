use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub async fn new() -> Result<Self, ()> { Ok(Self) } }
pub struct Cart;
impl Cart { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
#[container]
pub struct Bank {
    #[singleton(async = true, fallible = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[transient(async = true, fallible = true, implementation = RemoteVault)]
    fresh: Arc<dyn Vault>,
    #[transient(deps = [fresh])]
    cart: Cart,
}
