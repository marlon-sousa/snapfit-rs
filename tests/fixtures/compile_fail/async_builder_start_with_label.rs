use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

pub struct Catalog;

pub struct CatalogBuilder;

impl Catalog {
    pub async fn builder() -> CatalogBuilder {
        CatalogBuilder
    }
}

impl CatalogBuilder {
    pub fn origin(self, _origin: Arc<Config>) -> Self {
        self
    }

    pub async fn build(self) -> Catalog {
        Catalog
    }
}

#[container]
pub struct Shelves {
    #[singleton(build = default)]
    config: Arc<Config>,

    #[singleton(
        deps = [origin =
            config],
        async = true,
        build = builder
    )]
    catalog: Arc<Catalog>,
}
