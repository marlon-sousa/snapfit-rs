use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct FolderFiles;

pub struct SiteWriter;

pub struct SiteWriterBuilder;

impl SiteWriter {
    pub fn make() -> SiteWriterBuilder {
        SiteWriterBuilder
    }
}

impl SiteWriterBuilder {
    pub fn disk(self, _disk: Arc<FolderFiles>) -> Self {
        self
    }

    pub fn build(self, _copies: u8) -> SiteWriter {
        SiteWriter
    }
}

#[container(field_defaults(leaf_build = default))]
pub struct Site {
    #[singleton]
    folder_files: Arc<FolderFiles>,

    #[singleton(deps = [disk = folder_files], build = builder(start = make))]
    site_writer: Arc<SiteWriter>,
}
