use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
pub struct Choice;
impl RemoteVault { pub async fn new() -> LocalVault { LocalVault } }
pub struct Cart;
impl Cart { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(async = true, context = &Choice, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[transient(deps = [vault], context = &Choice)]
    cart: Cart,
}
