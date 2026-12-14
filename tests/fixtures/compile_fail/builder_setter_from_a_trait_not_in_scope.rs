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
    pub fn build(self) -> SiteWriter {
        SiteWriter
    }
}

mod extensions {
    use std::sync::Arc;

    use super::{FolderFiles, SiteWriterBuilder};

    pub trait Files {
        fn folder_files(self, files: Arc<FolderFiles>) -> Self;
    }

    impl Files for SiteWriterBuilder {
        fn folder_files(self, _files: Arc<FolderFiles>) -> Self {
            self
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
