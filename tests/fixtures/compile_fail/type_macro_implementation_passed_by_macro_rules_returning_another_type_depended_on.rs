use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub fn new() -> LocalVault { LocalVault } }
pub struct Cart;
impl Cart { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
macro_rules! remote { () => { RemoteVault }; }
macro_rules! shop {
    ($imp:ty) => {
        #[container]
        pub struct Shop {
            #[transient(implementation = $imp)]
            vault: Arc<dyn Vault>,
            #[transient(deps = [vault])]
            cart: Cart,
            #[transient(deps = [vault, cart])]
            till: Cart2,
        }
    };
}
pub struct Cart2;
impl Cart2 { pub fn new(_v: Arc<dyn Vault>, _c: Cart) -> Self { Self } }
shop!(remote!());
