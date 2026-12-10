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
    pub fn folder_files(self, _files: Arc<FolderFiles>) -> Self {
        self
    }
}

mod extensions {
    use super::{SiteWriter, SiteWriterBuilder};

    pub trait Finish {
        fn build(self) -> SiteWriter;
    }

    impl Finish for SiteWriterBuilder {
        fn build(self) -> SiteWriter {
            SiteWriter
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
