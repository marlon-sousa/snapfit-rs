use std::fmt::Debug;

pub trait Holds<X: Debug> {}

#[snapfit::static_dispatch]
pub trait Store<T: Iterator>: {
    // Holds asks for Debug.
    type Row: Holds<T::Item>;

    fn first(&self) -> Self::Row;
}
