use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub async fn new() -> LocalVault { LocalVault } }
pub struct Cart;
impl Cart { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_v: Arc<dyn Vault>, _c: Cart) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(async = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[transient(deps = [vault])]
    cart: Cart,
    #[transient(deps = [vault, cart])]
    till: Till,
}
