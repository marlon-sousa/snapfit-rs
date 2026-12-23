pub const LENGTH: usize = 4;

#[snapfit::static_dispatch]
pub trait Buffer {
    fn fill(&self, bytes: [u8; LENGHT]);
}
