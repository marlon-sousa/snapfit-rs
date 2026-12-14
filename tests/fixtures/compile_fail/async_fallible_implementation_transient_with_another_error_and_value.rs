use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
pub struct Cart;
impl Cart { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
#[derive(Debug)]
pub struct OtherError;
impl std::fmt::Display for OtherError { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("other") } }
impl std::error::Error for OtherError {}
impl RemoteVault { pub async fn new() -> Result<LocalVault, OtherError> { Ok(LocalVault) } }
#[container]
pub struct Shop {
    #[transient(async = true, fallible = true, error = std::io::Error, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[transient(deps = [vault])]
    cart: Cart,
}
