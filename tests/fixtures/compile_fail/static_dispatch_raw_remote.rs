#[snapfit::static_dispatch(r#remote = std::fmt::Display)]
pub trait Display {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result;
}
