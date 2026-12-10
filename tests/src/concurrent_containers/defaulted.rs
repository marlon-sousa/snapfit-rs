//! The shop of the parent module, whose database and payments are async
//! because the container's `field_defaults` say so, not because they write it.

use std::sync::Arc;

use snapfit::container;

use super::{Checkout, Database, Payments, Settings};

/// The settings and the checkout write `async = false`; the database and
/// the payments write no `async` and follow `field_defaults(async = true)`.
#[container(concurrent_build = true, field_defaults(async = true))]
pub struct DefaultedShop {
    #[singleton(async = false, build = default)]
    settings: Arc<Settings>,
    #[singleton(deps = [settings], build = constructor(connect))]
    database: Arc<Database>,
    #[singleton(deps = [settings], build = constructor(connect))]
    payments: Arc<Payments>,
    #[singleton(deps = [database, payments], async = false)]
    checkout: Arc<Checkout>,
}
