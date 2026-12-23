use std::sync::Arc;
use snapfit::container;
use snapfit as di;
use snapfit::container as wired;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container]
#[container(crate = snapfit)]
pub struct Twice {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[snapfit::container]
pub struct TwiceThroughSnapfit {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[container]
#[container]
pub struct ThreeTimes {
    #[singleton]
    config: Arc<Config>,

    plain: Arc<Config>,
}

macro_rules! contained {
    ($name:ident, $(#[$attribute:meta])*) => {
        #[container]
        $(#[$attribute])*
        pub struct $name {
            #[singleton]
            config: Arc<Config>,
        }
    };
}

contained!(
    ThroughAMacro,
    #[container]
);

#[container]
#[cfg_attr(all(), container)]
pub struct UnderACondition {
    #[singleton]
    config: Arc<Config>,
}

#[snapfit::container]
#[container]
pub struct SnapfitFirst {
    #[singleton]
    config: Arc<Config>,
}

#[snapfit::container]
#[snapfit::container]
pub struct SnapfitTwice {
    #[singleton]
    config: Arc<Config>,
}

#[di::container(crate = di)]
#[di::container(crate = di)]
pub struct Renamed {
    #[singleton]
    config: Arc<Config>,
}

#[wired]
#[container]
pub struct ImportedFirst {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[container(
    crate = snapfit,
    bogus = 1,
    concurrent_build = maybe,
)]
pub struct WithBadSettings {
    #[singleton(oops = 1)]
    config: Arc<Config>,
}

mod via {
    pub use snapfit as di;
}

#[container]
#[via::di::container(crate = via::di)]
pub struct ThroughItsOwnCrate {
    #[singleton]
    config: Arc<Config>,
}

#[di::container(crate = "di")]
#[di::container(crate = di)]
pub struct AfterAQuotedCrate {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[container = "x"]
pub struct WithAValue {
    #[singleton]
    config: Arc<Config>,
}

#[container(bogus = 1)]
#[container(bogus = 2)]
#[container(crate = snapfit, crate = snapfit)]
pub struct EachWithBadSettings {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[container(= =)]
pub struct WithUnreadableSettings {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[container(field_defaults(
    leaf_build = zzz,
    bogus = 2,
))]
pub struct WithBadFieldDefaults {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[container(parent = Config)]
pub struct WithAPlannedSetting {
    #[singleton]
    config: Arc<Config>,
}

#[snapfit::static_dispatch]
pub trait Store {
    fn id(&self) -> u8;
}
pub struct Memory;
impl Memory { pub fn new() -> Self { Self } }
impl Store for Memory { fn id(&self) -> u8 { 1 } }

#[container]
#[snapfit::container(crate = snapfit)]
#[static_dispatch_for(Store as Stores)]
pub struct WithADispatchedField {
    #[singleton(implementation = Memory)]
    store: Arc<Stores>,
}

#[container]
#[cfg_attr(any(), container)]
pub struct UnderAConditionThatIsFalse {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[di::container(crate = di)]
#[di::container]
pub struct ThroughTheCrateOfTheSecond {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[di::container]
#[container(crate = di)]
pub struct ThroughTheCrateOfTheThird {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[snapfit::container(bogus = 1)]
pub struct Tuple(Arc<Config>);

contained!(
    WithBadSettingsThroughAMacro,
    #[di::container(crate = di, bogus = 1)]
    #[snapfit::container(bogus = 2)]
);

#[container]
#[cfg_attr(all(), snapfit::container(bogus = 1))]
pub struct WithBadSettingsUnderACondition {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[container{bogus = 1}]
#[container[bogus = 2]]
pub struct InOtherBrackets {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[::snapfit::container(
    field_defaults(),
    field_defaults(),
)]
pub struct WithAnEmptyGroupTwice {
    #[singleton]
    config: Arc<Config>,
}
