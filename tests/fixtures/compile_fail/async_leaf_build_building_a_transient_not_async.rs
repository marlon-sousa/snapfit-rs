use snapfit::container;

pub struct Archive;
impl Archive {
    pub async fn open() -> Self { Self }
}

#[container(field_defaults(leaf_build = constructor(open)))]
pub struct Library {
    #[transient]
    archive: Archive,
}
