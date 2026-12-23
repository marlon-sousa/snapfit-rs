use std::sync::Arc;
use snapfit::container;

pub struct Catalog;
pub struct CatalogBuilder;
impl Catalog {
    pub fn builder() -> CatalogBuilder { CatalogBuilder }
}
impl CatalogBuilder {
    pub async fn build(self) -> Catalog { Catalog }
}
pub struct Database;
impl Database {
    pub async fn connect() -> Self { Self }
}

#[container]
pub struct Shop {
    #[singleton(build = builder)]
    catalog: Arc<Catalog>,
    #[singleton(async = true, build = constructor(connect))]
    db: Arc<Database>,
}
