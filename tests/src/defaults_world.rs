//! What the scenarios about field defaults built, kept apart from the rest of the world.

use snapfit::{AsyncContainer, BuildError, FallibleContainer};

use crate::defaults_containers::console::{Console, ConsoleSessionError, Session};
use crate::defaults_containers::kitchen::Kitchen;
use crate::defaults_containers::pantry::{Cellar, Order, Pantry};

#[derive(Default)]
pub struct DefaultsRuns {
    pantry: Option<Pantry>,
    order: Option<Result<Order, BuildError>>,
    failure: Option<BuildError>,
    kitchen: Option<Kitchen>,
    session: Option<Result<Session, ConsoleSessionError>>,
}

impl DefaultsRuns {
    pub fn open_pantry(&mut self) {
        let pantry = Pantry::try_new().expect("every field of the pantry builds");
        self.order = Some(pantry.try_get_order());
        self.pantry = Some(pantry);
    }

    pub fn pantry(&self) -> &Pantry {
        self.pantry
            .as_ref()
            .expect("the pantry must be opened before Then assertions")
    }

    pub fn order(&self) -> &Result<Order, BuildError> {
        self.order
            .as_ref()
            .expect("an order must be taken before Then assertions")
    }

    pub fn open_cellar(&mut self) {
        self.failure = <Cellar as FallibleContainer>::try_new().err();
    }

    pub fn failure(&self) -> &BuildError {
        self.failure
            .as_ref()
            .expect("the cellar must have failed to open before Then assertions")
    }

    pub async fn open_kitchen(&mut self) {
        self.kitchen = Some(<Kitchen as AsyncContainer>::new().await);
    }

    pub fn open_session(&mut self) {
        self.session = Some(Console::new().try_get_session());
    }

    pub fn session(&self) -> &Result<Session, ConsoleSessionError> {
        self.session
            .as_ref()
            .expect("a session must be opened before Then assertions")
    }

    pub fn kitchen(&self) -> &Kitchen {
        self.kitchen
            .as_ref()
            .expect("the kitchen must be opened before Then assertions")
    }
}
