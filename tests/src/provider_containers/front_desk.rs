//! A front desk whose transients take the guest being served, borrowed,
//! listed by fields that cannot pass that guest on, and so receive their
//! providers: a singleton, a transient with no context, and one whose
//! context is the guest under another name, and a factory whose context is
//! a booking that holds the guest.

use std::error::Error;
use std::fmt;

use snapfit::container;

/// The guest a getter or a provider's `get` is given.
pub struct Guest {
    pub name: &'static str,
}

/// The guest under another name, which snapfit cannot tell is the same type.
pub type Visitor = Guest;

/// A greeting a factory writes for the guest it is given.
pub struct Greeting {
    pub text: String,
}

/// A booking, the context of a confirmation, which holds its guest.
pub struct Booking {
    pub guest: Guest,
    pub nights: u8,
}

/// A confirmation a factory writes for a booking, greeting its guest
/// through the greeting's provider.
pub struct Confirmation {
    pub text: String,
}

/// A room key, a leaf whose own `new` takes no guest.
pub struct RoomKey {
    pub room: u16,
}

impl RoomKey {
    pub fn new() -> Self {
        Self { room: 101 }
    }
}

#[derive(Debug)]
pub struct NoName;

impl fmt::Display for NoName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the guest gave no name")
    }
}

impl Error for NoName {}

/// A check-in a factory makes for the guest it is given, which fails for
/// a guest with no name.
pub struct CheckIn {
    pub guest: &'static str,
}

/// A concierge built once, which greets every guest and hands out keys.
pub struct Concierge {
    greetings: FrontDeskGreetingProvider,
    keys: FrontDeskRoomKeyProvider,
}

impl Concierge {
    pub fn new(greetings: FrontDeskGreetingProvider, keys: FrontDeskRoomKeyProvider) -> Self {
        Self { greetings, keys }
    }

    pub fn welcome(&self, guest: &Guest) -> (Greeting, RoomKey) {
        (self.greetings.get(guest), self.keys.get(guest))
    }
}

/// A transient with no context, which greets whoever it is asked to and
/// checks them in.
pub struct Bellhop {
    greetings: FrontDeskGreetingProvider,
    check_ins: FrontDeskCheckInProvider,
}

impl Bellhop {
    pub fn new(greetings: FrontDeskGreetingProvider, check_ins: FrontDeskCheckInProvider) -> Self {
        Self {
            greetings,
            check_ins,
        }
    }

    pub fn greet(&self, guest: &Guest) -> Greeting {
        self.greetings.get(guest)
    }

    pub fn check_in(&self, guest: &Guest) -> Result<CheckIn, snapfit::BuildError> {
        self.check_ins.get(guest)
    }
}

/// A transient whose context is the guest as a visitor, another spelling
/// of the greeting's.
pub struct Usher {
    greetings: FrontDeskGreetingProvider,
}

impl Usher {
    pub fn new(greetings: FrontDeskGreetingProvider) -> Self {
        Self { greetings }
    }

    pub fn greet(&self, visitor: &Visitor) -> Greeting {
        self.greetings.get(visitor)
    }
}

#[container]
pub struct FrontDesk {
    #[singleton(deps = [greeting, room_key])]
    concierge: std::sync::Arc<Concierge>,

    #[transient(context = &Guest, build = factory)]
    greeting: Greeting,

    #[transient(context = &Guest)]
    room_key: RoomKey,

    #[transient(context = &Guest, build = factory, fallible = true)]
    check_in: CheckIn,

    // Its getter is get_bellhop: a check-in that fails reaches it only
    // through the provider's get.
    #[transient(deps = [greeting, check_in])]
    bellhop: Bellhop,

    #[transient(deps = [greeting], context = &Visitor)]
    usher: Usher,

    #[transient(deps = [greeting], context = &Booking, build = factory)]
    confirmation: Confirmation,
}

impl FrontDeskFactories for FrontDesk {
    fn build_greeting(inputs: FrontDeskGreetingInputs<'_>) -> Greeting {
        Greeting {
            text: format!("Welcome, {}", inputs.context.name),
        }
    }

    fn build_confirmation(inputs: FrontDeskConfirmationInputs<'_>) -> Confirmation {
        let greeting = inputs.greeting.get(&inputs.context.guest);
        Confirmation {
            text: format!("{}, for {} nights", greeting.text, inputs.context.nights),
        }
    }

    fn build_check_in(
        inputs: FrontDeskCheckInInputs<'_>,
    ) -> Result<CheckIn, Box<dyn Error + Send + Sync>> {
        match inputs.context.name {
            "" => Err(Box::new(NoName)),
            name => Ok(CheckIn { guest: name }),
        }
    }
}
