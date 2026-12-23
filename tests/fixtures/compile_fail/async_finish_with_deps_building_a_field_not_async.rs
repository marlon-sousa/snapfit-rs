use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config {
    pub fn new() -> Self {
        Self
    }
}
pub struct Catalog;
pub struct CatalogBuilder;

impl Catalog {
    pub fn builder() -> CatalogBuilder {
        CatalogBuilder
    }
}

impl CatalogBuilder {
    pub fn config(self, _c: Arc<Config>) -> Self {
        self
    }
    pub async fn build(self) -> Catalog {
        Catalog
    }
}

#[container]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,
    #[singleton(deps = [config], build = builder)]
    catalog: Arc<Catalog>,
}
