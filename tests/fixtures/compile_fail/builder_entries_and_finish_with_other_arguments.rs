use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct FolderFiles;

#[derive(Default)]
pub struct MemoryFiles;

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

    pub fn memory_files(self, _memory: Arc<MemoryFiles>, _copies: u16) -> Self {
        self
    }

    pub fn build(self, _copies: u32) -> SiteWriter {
        SiteWriter
    }
}

#[container(field_defaults(leaf_build = default))]
pub struct Site {
    #[singleton]
    folder_files: Arc<FolderFiles>,

    #[singleton]
    memory_files: Arc<MemoryFiles>,

    #[singleton(deps = [folder_files, memory_files], build = builder)]
    site_writer: Arc<SiteWriter>,
}
