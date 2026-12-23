pub trait Reads<T> {}

#[snapfit::static_dispatch]
pub trait Orders: Reads<Ordr> {
    fn count(&self) -> u32;
}

#[snapfit::static_dispatch]
pub trait Store<T>: Send + Reads<Itm> {
    fn put(&self, item: T);
}
