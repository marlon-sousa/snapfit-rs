//! Containers whose concurrent build does not complete: a build fails, or
//! panics, or the caller drops it, while another is still running.

use std::sync::Arc;

use snapfit::container;

use super::{record, wait};

/// A boiler that records when it is dropped.
pub struct Boiler;

/// Records that a build stopped before it finished.
struct Heating {
    finished: bool,
}

impl Drop for Heating {
    fn drop(&mut self) {
        if !self.finished {
            record("boiler interrupted");
        }
    }
}

impl Boiler {
    pub async fn heat() -> Self {
        record("boiler started");
        let mut heating = Heating { finished: false };
        wait(4).await;
        heating.finished = true;
        record("boiler finished");
        Self
    }
}

impl Drop for Boiler {
    fn drop(&mut self) {
        record("boiler dropped");
    }
}

pub struct Grinder;

impl Grinder {
    pub async fn connect() -> Result<Self, String> {
        wait(1).await;
        record("grinder failed");
        Err("the grinder is jammed".to_string())
    }

    #[expect(clippy::panic, reason = "the scenario is about a panic")]
    pub async fn explode() -> Self {
        wait(1).await;
        panic!("the grinder exploded")
    }
}

pub struct Barista;

impl Barista {
    pub fn new(_grinder: Arc<Grinder>, _boiler: Arc<Boiler>) -> Self {
        record("barista started");
        Self
    }
}

/// A barista gives up at the grinder's failure, so that no build waits for
/// the boiler any longer. `handle_boiler` is named as the handle on `boiler`
/// is, which must not clash; it is read first, or a clash would go unseen.
#[container(concurrent_build = true)]
pub struct Cafe {
    #[singleton(async = true, fallible = true, build = constructor(connect))]
    handle_boiler: Arc<Grinder>,
    #[singleton(async = true, build = constructor(heat))]
    boiler: Arc<Boiler>,
    #[singleton(deps = [handle_boiler, boiler])]
    barista: Arc<Barista>,
}

/// The same cafe, whose grinder panics instead.
#[container(concurrent_build = true)]
pub struct BrokenCafe {
    #[singleton(async = true, build = constructor(explode))]
    grinder: Arc<Grinder>,
    #[singleton(async = true, build = constructor(heat))]
    boiler: Arc<Boiler>,
    #[singleton(deps = [grinder, boiler])]
    barista: Arc<Barista>,
}
