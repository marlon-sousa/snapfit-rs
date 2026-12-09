use std::sync::Arc;
use snapfit::container;

pub struct Catalog;

pub struct CatalogBuilder;

impl Catalog {
    pub async fn plan() -> CatalogBuilder {
        CatalogBuilder
    }
}

impl CatalogBuilder {
    pub async fn dispatch(self) -> Catalog {
        Catalog
    }
}

#[container]
pub struct Shelves {
    #[singleton(
        async = true,
        build = builder(start = plan,
            finish = dispatch)
    )]
    catalog: Arc<Catalog>,
}
