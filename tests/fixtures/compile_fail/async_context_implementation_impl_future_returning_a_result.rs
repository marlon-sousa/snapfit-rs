use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
pub struct Choice;
impl RemoteVault { pub fn new() -> impl std::future::Future<Output = Result<RemoteVault, std::io::Error>> { async { Ok(RemoteVault) } } }
pub struct Cart;
impl Cart { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(
        async = true,
        context = &Choice,
        implementation = RemoteVault,
    )]
    vault: Arc<dyn Vault>,
    #[transient(deps = [vault], context = &Choice)]
    cart: Cart,
}
