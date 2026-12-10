//! Containers that say once, in `field_defaults`, how their fields are
//! built: fallible or async by default, with fields that say otherwise, and
//! leaves built by a named constructor that is awaited or can fail, and a
//! transient that names its error, fallible by default.

pub mod console;
pub mod kitchen;
pub mod pantry;
