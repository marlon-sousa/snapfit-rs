use std::marker::PhantomData;
use snapfit::container;
pub struct Tag<T>(PhantomData<T>);
#[derive(Debug)] pub struct E;
impl std::fmt::Display for E { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("e") } }
impl std::error::Error for E {}
impl<T> Tag<T> { pub fn new() -> Result<Self, E> { Ok(Self(PhantomData)) } }
macro_rules! tag_type { () => { Tag<Self> }; }
#[container]
pub struct Shop {
    #[transient(fallible = true)]
    tag: tag_type!(),
}
