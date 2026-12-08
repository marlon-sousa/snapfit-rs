#[snapfit::static_dispatch(remote = other::Store<u32, u64>)]
pub trait Database {
    fn source(&self) -> &'static str;
}
