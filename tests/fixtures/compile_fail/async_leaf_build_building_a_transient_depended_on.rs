use snapfit::container;
pub struct Archive;
impl Archive { pub async fn open() -> Self { Self } }
pub struct Shelf;
impl Shelf { pub fn new(_a: Archive) -> Self { Self } }
#[container(field_defaults(leaf_build = constructor(open)))]
pub struct Library {
    #[transient]
    archive: Archive,
    #[transient(deps = [archive])]
    shelf: Shelf,
}
