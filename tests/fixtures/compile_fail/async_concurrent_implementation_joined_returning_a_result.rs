use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault { pub async fn new() -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) } }
pub struct Clock;
impl Clock { pub async fn new() -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_v: Arc<dyn Vault>, _c: Clock) -> Self { Self } }
#[container(concurrent_build = true)]
pub struct Shop {
    #[transient(
        async = true,
        implementation = RemoteVault,
    )]
    vault: Arc<dyn Vault>,
    #[transient(async = true)]
    clock: Clock,
    #[transient(deps = [vault, clock])]
    cart: Cart,
}
