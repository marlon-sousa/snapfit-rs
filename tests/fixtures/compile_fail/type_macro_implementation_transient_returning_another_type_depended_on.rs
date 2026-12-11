use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub fn new() -> LocalVault { LocalVault } }
macro_rules! remote { () => { RemoteVault }; }
pub struct Cart;
impl Cart { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(implementation = remote!())]
    vault: Arc<dyn Vault>,
    #[transient(deps = [vault])]
    cart: Cart,
}
