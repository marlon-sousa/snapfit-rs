use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault { pub async fn new() -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) } }
pub struct Teller;
impl Teller { pub fn new(_v: Arc<dyn Vault>) -> Self { Self } }
macro_rules! bank {
    ($imp:ty) => {
        #[container]
        pub struct Bank {
            #[transient(async = true, implementation = $imp)]
            vault: Arc<dyn Vault>,
            #[transient(deps = [vault])]
            teller: Teller,
        }
    };
}
bank!(RemoteVault);
