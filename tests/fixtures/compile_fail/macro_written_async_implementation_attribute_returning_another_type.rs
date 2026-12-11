use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct RemoteVault;
pub struct LocalVault;
impl Vault for RemoteVault {}
impl Vault for LocalVault {}
impl RemoteVault { pub async fn new() -> LocalVault { LocalVault } }
macro_rules! bank {
    ($(#[$a:meta])* $f:ident : $t:ty) => {
        #[container]
        pub struct Bank { $(#[$a])* $f: $t, }
    };
}
bank!(#[singleton(async = true, implementation = RemoteVault)] vault: Arc<dyn Vault>);
