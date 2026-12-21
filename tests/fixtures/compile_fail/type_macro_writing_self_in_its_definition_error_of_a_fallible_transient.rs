use std::marker::PhantomData;
use snapfit::container;
#[derive(Debug)]
pub struct Oops<T>(PhantomData<T>);
impl<T> std::fmt::Display for Oops<T> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("oops") } }
impl<T: std::fmt::Debug> std::error::Error for Oops<T> {}
pub struct Lock;
impl Lock { pub fn new<T>() -> Result<Self, Oops<T>> { Ok(Self) } }
macro_rules! oops_type { () => { Oops<Self> }; }
#[container]
pub struct Shop {
    #[transient(fallible = true, error = oops_type!())]
    lock: Lock,
}
pub fn read(s: &Shop) { let _ = s.try_get_lock(); }
