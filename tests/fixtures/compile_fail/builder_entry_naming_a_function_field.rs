use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct FolderFiles;

pub struct SiteWriter;

pub struct SiteWriterBuilder {
    pub folder_files: fn(Arc<FolderFiles>) -> SiteWriterBuilder,
}

fn fresh(_files: Arc<FolderFiles>) -> SiteWriterBuilder {
    SiteWriterBuilder { folder_files: fresh }
}

impl SiteWriter {
    pub fn builder() -> SiteWriterBuilder {
        SiteWriterBuilder { folder_files: fresh }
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
