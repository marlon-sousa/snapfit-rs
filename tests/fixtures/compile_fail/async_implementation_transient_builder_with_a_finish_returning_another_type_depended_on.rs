use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
pub struct RemoteVaultBuilder;
impl RemoteVault { pub fn start() -> RemoteVaultBuilder { RemoteVaultBuilder } }
impl RemoteVaultBuilder { pub async fn done(self) -> LocalVault { LocalVault } }
pub struct Cart;
impl Cart { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
pub struct Till;
impl Till { pub async fn new(_v: Arc<dyn Vault>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(
        async = true,
        implementation = RemoteVault,
        build = builder(
            start = start,
            finish = done,
        ),
    )]
    vault: Arc<dyn Vault>,
    #[transient(deps = [vault])]
    cart: Cart,
    #[transient(deps = [vault], async = true)]
    till: Till,
}
