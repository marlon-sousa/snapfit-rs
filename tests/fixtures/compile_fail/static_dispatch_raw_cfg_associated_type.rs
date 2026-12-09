#[snapfit::static_dispatch]
pub trait Database {
    #[r#cfg(not(any()))]
    type Row;

    fn find(&self, id: u32) -> Self::Row;
}
