pub const LENGTH: usize = 4;

pub trait Reads<T> {}

#[snapfit::static_dispatch]
pub trait Buffer<T>: Reads<[u8; LENGHT]> {
    fn fill(&self, item: T);
}
