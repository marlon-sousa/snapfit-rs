use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub async fn new() -> LocalVault { LocalVault } }
pub struct Cart;
impl Cart { pub fn new(_v: Arc<dyn Vault>, _w: Arc<dyn Vault>) -> Self { Self } }
#[container(concurrent_build = true)]
pub struct Shop {
    #[singleton(async = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[transient(async = true, implementation = RemoteVault)]
    fresh: Arc<dyn Vault>,
    #[transient(deps = [vault, fresh])]
    cart: Cart,
}
