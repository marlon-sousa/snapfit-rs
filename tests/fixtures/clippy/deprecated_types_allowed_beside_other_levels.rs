//! Allows of a deprecated type beside other levels: a container's over each
//! level its transients write, and expectations, each with its reason, in a
//! crate that clippy warns of every `allow` it finds. Nothing warns.

#![warn(
    clippy::allow_attributes,
    clippy::allow_attributes_without_reason,
    clippy::duplicated_attributes
)]

use std::sync::Arc;

use snapfit::container;

#[deprecated]
#[derive(Default)]
pub struct Old;

pub struct User;

#[expect(deprecated, reason = "the user takes the old type")]
impl User {
    pub fn new(_old: Arc<Old>, _fresh: Old) -> Self {
        Self
    }
}

#[container]
#[expect(deprecated, reason = "the shop keeps the old type")]
pub struct Shop {
    #[singleton(build = default)]
    #[expect(deprecated, reason = "kept")]
    old: Arc<Old>,
    #[singleton(build = default)]
    other: Arc<Old>,
    #[transient(build = default)]
    #[expect(deprecated, reason = "kept")]
    fresh: Old,
    #[transient(deps = [old, fresh])]
    #[expect(deprecated, reason = "kept")]
    user: User,
}

#[container]
#[expect(deprecated, reason = "the stall keeps the old type")]
pub struct Stall {
    #[singleton(build = default)]
    old: Arc<Old>,
    #[transient(build = default)]
    #[warn(deprecated)]
    warned: Old,
    #[transient(build = default)]
    #[deny(deprecated)]
    denied: Old,
    #[transient(build = default)]
    #[forbid(deprecated)]
    forbidden: Old,
}
