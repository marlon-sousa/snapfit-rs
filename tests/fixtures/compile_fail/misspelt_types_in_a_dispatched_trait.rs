use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Database: Send + Sync {
    type Rows: From<Vec<Row>>;

    fn find(&self, id: Arc<OrderId>) -> u32;

    fn all(&self) -> Vec<Ordr>;

    fn put<T: Into<Entry>>(&self, item: T);

    async fn load(&self) -> Vec<Blob>;

    fn count(&self, _filter: Option<Filter>) -> u32 {
        0
    }
}
