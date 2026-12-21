use snapfit::{container, static_dispatch};
#[static_dispatch]
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub fn new() -> LocalVault { LocalVault } }
impl LocalVault { pub fn new() -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_v: Vaults) -> Self { Self } }
macro_rules! remote { () => { RemoteVault }; }
#[container]
#[static_dispatch_for(Vault as Vaults)]
pub struct Shop {
    #[transient(implementation = remote!())]
    vault: Vaults,
    #[transient(implementation = LocalVault)]
    other: Vaults,
    #[transient(deps = [vault])]
    cart: Cart,
    #[transient(deps = [vault])]
    till: Cart,
}
