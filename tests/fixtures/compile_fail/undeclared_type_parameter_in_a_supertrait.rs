pub trait Reads<T> {}

#[snapfit::static_dispatch]
pub trait Orders: Reads<T> {
    fn count(&self) -> u32;
}
