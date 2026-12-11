use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct FolderFiles;

#[derive(typed_builder::TypedBuilder)]
pub struct SiteWriter {
    folder_files: Arc<FolderFiles>,
    memory_files: Arc<FolderFiles>,
}

#[container(field_defaults(leaf_build = default))]
pub struct Site {
    #[singleton]
    folder_files: Arc<FolderFiles>,

    #[singleton(deps = [folder_files], build = builder)]
    site_writer: Arc<SiteWriter>,
}
