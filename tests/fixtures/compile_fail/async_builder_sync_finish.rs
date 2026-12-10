use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

pub struct Catalog;

pub struct CatalogBuilder;

impl Catalog {
    pub fn builder() -> CatalogBuilder {
        CatalogBuilder
    }
}

impl CatalogBuilder {
    pub fn config(self, _config: Arc<Config>) -> Self {
        self
    }

    pub fn build(self) -> Catalog {
        Catalog
    }
}

#[container]
pub struct Shelves {
    #[singleton(build = default)]
    config: Arc<Config>,

    #[singleton(
        deps = [config],
        async = true,
        build = builder
    )]
    catalog: Arc<Catalog>,
}
