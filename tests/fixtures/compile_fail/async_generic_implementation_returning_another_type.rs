use std::sync::Arc;
use snapfit::container;
pub trait Vault {}
pub struct Cache<T>(std::marker::PhantomData<T>);
impl<T> Vault for Cache<T> {}
impl<T> Cache<T> { pub async fn new() -> Cache<u16> { Cache(std::marker::PhantomData) } }
#[container]
pub struct Bank {
    #[singleton(async = true, implementation = Cache<u8>)]
    vault: Arc<dyn Vault>,
}
