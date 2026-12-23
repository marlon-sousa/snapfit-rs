#[snapfit::static_dispatch]
#[warn(clippy::type_repetition_in_bounds)]
pub trait Store<T: Clone>
where
    T: Send,
{
    fn put(&self, item: T);
}
