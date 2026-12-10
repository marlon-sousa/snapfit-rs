use std::sync::Arc;
use snapfit::container;

pub struct Catalog;

pub struct CatalogBuilder;

#[derive(Debug)]
pub struct Missing;

impl std::fmt::Display for Missing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the catalog is missing")
    }
}

impl std::error::Error for Missing {}

impl Catalog {
    pub fn builder() -> CatalogBuilder {
        CatalogBuilder
    }
}

impl CatalogBuilder {
    pub async fn build(self) -> Result<Catalog, Missing> {
        Ok(Catalog)
    }
}

#[container]
pub struct Shop {
    #[singleton(fallible = true, build = builder)]
    catalog: Arc<Catalog>,
}
