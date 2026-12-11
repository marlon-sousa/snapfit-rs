use snapfit::container;
#[snapfit::static_dispatch]
pub trait Vault { fn id(&self) -> u8; }
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault { fn id(&self) -> u8 { 1 } }
impl Vault for LocalVault { fn id(&self) -> u8 { 2 } }
impl RemoteVault { pub async fn new() -> LocalVault { LocalVault } }
impl LocalVault { pub fn new() -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_v: Vaults) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_v: Vaults, _c: Cart) -> Self { Self } }
#[container]
#[static_dispatch_for(Vault as Vaults)]
pub struct Bank {
    #[transient(async = true, implementation = RemoteVault)]
    vault: Vaults,
    #[transient(implementation = LocalVault)]
    spare: Vaults,
    #[transient(deps = [vault])]
    cart: Cart,
    #[transient(deps = [vault, cart])]
    till: Till,
}
