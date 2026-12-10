use std::sync::Arc;
use snapfit::container;

pub struct Session;
impl Session {
    pub async fn new() -> Self { Self }
}
pub struct Shopper;
impl Shopper {
    pub fn new(_p: ShopSessionProvider) -> Self { Self }
}

#[container]
pub struct Shop {
    #[transient]
    session: Session,
    #[singleton(deps = [session])]
    shopper: Arc<Shopper>,
}
