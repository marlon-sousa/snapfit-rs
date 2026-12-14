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
    pub fn folder_files(self, _disk: Arc<FolderFiles>, _copies: u8) -> Self {
        self
    }

    pub fn build(self, _copies: u8) -> SiteWriter {
        SiteWriter
    }
}

macro_rules! site {
    ($dependency:ident, $build:ident) => {
        #[container(field_defaults(leaf_build = default))]
        pub struct Site {
            #[singleton]
            $dependency: Arc<FolderFiles>,

            #[singleton(deps = [$dependency], build = $build)]
            site_writer: Arc<SiteWriter>,
        }
    };
}

site!(folder_files, builder);
