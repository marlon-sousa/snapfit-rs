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
    pub fn disk(self, _disk: Arc<FolderFiles>, _copies: u8) -> Self {
        self
    }

    pub fn done(self, _copies: u16) -> SiteWriter {
        SiteWriter
    }
}

#[container(field_defaults(leaf_build = default))]
pub struct Site {
    #[singleton]
    folder_files: Arc<FolderFiles>,

    #[singleton(deps = [disk = folder_files], build = builder(finish = done))]
    site_writer: Arc<SiteWriter>,
}
