use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub async fn new() -> LocalVault { LocalVault } }
macro_rules! bank {
    ($imp:ty, $t:ty) => {
        #[container]
        pub struct Bank {
            #[singleton(async = true, implementation = $imp)]
            vault: $t,
        }
    };
}
bank!(RemoteVault, Arc<dyn Vault>);
