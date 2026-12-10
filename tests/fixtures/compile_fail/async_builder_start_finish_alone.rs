use std::sync::Arc;
use snapfit::container;

pub struct Catalog;

pub struct CatalogBuilder;

impl Catalog {
    pub async fn builder() -> CatalogBuilder {
        CatalogBuilder
    }
}

impl CatalogBuilder {
    pub async fn build(self) -> Catalog {
        Catalog
    }
}

#[container]
pub struct Shelves {
    #[singleton(
        async = true,
        build = builder
    )]
    catalog: Arc<Catalog>,
}
