use std::sync::Arc;

pub trait Reads<T> {}

#[snapfit::static_dispatch]
pub trait Orders: Reads<Ordr>
where
    Arc<Rw>: Send,
{
    fn count(&self) -> u32;
}

#[snapfit::static_dispatch]
pub trait Store<T>: Reads<Itm>
where
    Arc<Bx>: Send,
{
    fn put(&self, item: T);
}
