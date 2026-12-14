use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_v: Arc<dyn Vault>, _c: Cart) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[transient(deps = [vault])]
    cart: Cart,
    #[transient(deps = [vault, cart])]
    till: Till,
}
