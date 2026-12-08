#[snapfit::static_dispatch(remote = other::Store<u32, fn(u8) -> u8>)]
pub trait Database {
    fn source(&self) -> &'static str;
}
