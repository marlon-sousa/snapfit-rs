use std::sync::Arc;
#[snapfit::static_dispatch] pub trait Vault: Send + Sync {}
pub struct RemoteVault; impl Vault for RemoteVault {}
impl RemoteVault { pub async fn new() -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) } }
#[snapfit::container] #[static_dispatch_for(Vault as Vaults)]
pub struct Bank { #[singleton(async = true, implementation = RemoteVault)] vault: Arc<Vaults> }
