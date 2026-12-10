use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct FolderFiles;

pub struct SiteWriter;

pub struct SiteWriterBuilder;

impl SiteWriterBuilder {
    pub fn folder_files(self, _files: Arc<FolderFiles>) -> Self {
        self
    }

    pub fn build(self) -> SiteWriter {
        SiteWriter
    }
}

mod extensions {
    use super::{SiteWriter, SiteWriterBuilder};

    pub trait Start {
        fn builder() -> SiteWriterBuilder;
    }

    impl Start for SiteWriter {
        fn builder() -> SiteWriterBuilder {
            SiteWriterBuilder
        }
    }
}

#[container(field_defaults(leaf_build = default))]
pub struct Site {
    #[singleton]
    folder_files: Arc<FolderFiles>,

    #[singleton(deps = [folder_files], build = builder)]
    site_writer: Arc<SiteWriter>,
}
