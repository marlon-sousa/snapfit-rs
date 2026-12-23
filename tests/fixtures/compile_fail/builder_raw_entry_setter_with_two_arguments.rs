use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct FolderFiles;

pub struct SiteWriter;

pub struct SiteWriterBuilder;

impl SiteWriter {
    pub fn builder() -> SiteWriterBuilder {
        SiteWriterBuilder
    }
}

impl SiteWriterBuilder {
    pub fn r#type(self, _disk: Arc<FolderFiles>, _copies: u8) -> Self {
        self
    }

    pub fn build(self) -> SiteWriter {
        SiteWriter
    }
}

#[container(field_defaults(leaf_build = default))]
pub struct Site {
    #[singleton]
    r#type: Arc<FolderFiles>,

    #[singleton(deps = [r#type], build = builder)]
    site_writer: Arc<SiteWriter>,
}
