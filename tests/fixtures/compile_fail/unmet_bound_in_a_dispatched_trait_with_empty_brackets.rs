use std::fmt::Debug;

pub trait Holds<X: Debug> {}

#[snapfit::static_dispatch]
pub trait Store<> {
    type Item: Iterator;
    type Row: Holds<<Self::Item as Iterator>::Item>;

    fn first(&self) -> Self::Row;
}
