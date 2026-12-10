//! Two async containers whose terminal connects by an awaited constructor
//! that can fail: one connects, the other is offline.

use std::sync::Arc;

use snapfit::container;

#[derive(Default)]
pub struct Region;

/// A terminal that connects asynchronously, or fails to.
pub struct Terminal {
    pub till: &'static str,
}

impl Terminal {
    pub async fn connect(_region: Arc<Region>) -> Result<Self, String> {
        Ok(Self { till: "till 1" })
    }

    pub async fn connect_offline(_region: Arc<Region>) -> Result<Self, String> {
        Err("the terminal is offline".to_string())
    }
}

#[container]
pub struct KioskContainer {
    #[singleton(build = default)]
    region: Arc<Region>,

    #[singleton(deps = [region], async = true, fallible = true, build = constructor(connect))]
    terminal: Arc<Terminal>,
}

#[container]
pub struct OfflineKioskContainer {
    #[singleton(build = default)]
    region: Arc<Region>,

    #[singleton(
        deps = [region],
        async = true,
        fallible = true,
        build = constructor(connect_offline)
    )]
    terminal: Arc<Terminal>,
}
