use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct FolderFiles;

pub struct SiteWriter;

pub struct SiteWriterBuilder {
    pub folder_files: u8,
}

impl SiteWriter {
    pub fn builder() -> SiteWriterBuilder {
        SiteWriterBuilder { folder_files: 0 }
    }
}

impl SiteWriterBuilder {
    pub fn build(self) -> SiteWriter {
        SiteWriter
    }
}

#[container(field_defaults(leaf_build = default))]
pub struct Site {
    #[singleton]
    folder_files: Arc<FolderFiles>,

    #[singleton(deps = [folder_files], build = builder)]
    site_writer: Arc<SiteWriter>,
}
