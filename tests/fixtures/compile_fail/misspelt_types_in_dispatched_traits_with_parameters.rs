use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Store<T> {
    fn put(&self, item: T, id: Arc<Id1>);
}

#[snapfit::static_dispatch]
pub trait Queue<T: Clone> {
    fn push(&self, item: T, id: Arc<Id2>);
}

#[snapfit::static_dispatch]
pub trait Cache<T = u32> {
    fn keep(&self, item: T, id: Arc<Id3>);
}

#[snapfit::static_dispatch]
pub trait Reader<'a> {
    fn read(&self, from: &'a str, id: Arc<Id4>);
}

#[snapfit::static_dispatch]
pub trait Buffer<const SIZE: usize> {
    fn fill(&self, bytes: [u8; SIZE], id: Arc<Id5>);
}

#[snapfit::static_dispatch]
pub trait Pool<const SIZE: usize = 8> {
    fn take(&self, bytes: [u8; SIZE], id: Arc<Id6>);
}

#[snapfit::static_dispatch]
pub trait Index<T>
where
    T: Into<Id7>,
{
    fn add(&self, item: T);
}

#[snapfit::static_dispatch]
pub trait Ledger
where
    Arc<Id8>: Clone,
{
    fn total(&self) -> u32;
}
