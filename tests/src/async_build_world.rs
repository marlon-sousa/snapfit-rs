//! What the scenarios about async factories and builders built, kept apart from the rest of the world.

use snapfit::BuildError;

use crate::async_build_containers::{bakery, canteen, counter, kitchen, switchboard};
use crate::tasks::spawn;

#[derive(Default)]
pub struct AsyncBuildRuns {
    kitchen: Option<kitchen::Kitchen>,
    bakery: Option<bakery::Bakery>,
    failure: Option<BuildError>,
    tickets: Vec<u32>,
    call: Option<switchboard::Call>,
}

impl AsyncBuildRuns {
    pub async fn open_kitchen(&mut self) {
        self.kitchen = Some(kitchen::Kitchen::new().await);
    }

    /// Builds the kitchen on a thread of its own, which only a `Send`
    /// future of `new()` can be moved to.
    pub fn open_kitchen_on_another_thread(&mut self) {
        let built = spawn(kitchen::Kitchen::new())
            .join()
            .expect("the thread that builds the kitchen finishes");
        self.kitchen = Some(built);
    }

    pub fn kitchen(&self) -> &kitchen::Kitchen {
        self.kitchen
            .as_ref()
            .expect("the kitchen must be opened before Then assertions")
    }

    pub async fn open_bakery(&mut self) {
        self.bakery = Some(bakery::Bakery::new().await);
    }

    pub fn bakery(&self) -> &bakery::Bakery {
        self.bakery
            .as_ref()
            .expect("the bakery must be opened before Then assertions")
    }

    pub async fn open_canteen(&mut self) {
        self.failure = canteen::Canteen::try_new().await.err();
    }

    pub fn failure(&self) -> &BuildError {
        self.failure
            .as_ref()
            .expect("the canteen must have failed to open before Then assertions")
    }

    /// Opens the counter, which is sync, and awaits two tickets from it.
    pub async fn issue_two_tickets(&mut self) {
        let counter = counter::Counter::new();
        let first = counter.get_ticket().await;
        let second = counter.get_ticket().await;
        self.tickets = vec![first.number, second.number];
    }

    pub fn tickets(&self) -> &[u32] {
        &self.tickets
    }

    /// Places a call to the north server through a sync switchboard.
    pub async fn place_call(&mut self) {
        let board = switchboard::Switchboard::new();
        let choice = switchboard::ServerChoice {
            server: String::from("north"),
        };
        self.call = Some(board.get_call(&choice).await);
    }

    pub fn call(&self) -> &switchboard::Call {
        self.call
            .as_ref()
            .expect("a call must be placed before Then assertions")
    }
}
