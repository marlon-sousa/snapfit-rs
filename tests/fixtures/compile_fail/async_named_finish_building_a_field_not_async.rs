use std::sync::Arc;
use snapfit::container;

pub struct Catalog;
pub struct CatalogBuilder;

impl Catalog {
    pub fn builder() -> CatalogBuilder {
        CatalogBuilder
    }
}

impl CatalogBuilder {
    pub async fn done(self) -> Catalog {
        Catalog
    }
}

#[container]
pub struct Shop {
    #[singleton(build = builder(finish = done))]
    catalog: Arc<Catalog>,
}
