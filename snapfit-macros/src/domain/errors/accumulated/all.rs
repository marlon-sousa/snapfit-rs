//! Error: gathers a flat tuple of results of different types, keeping every
//! error of every result. Plays the role of its parent.

use super::DomainErrors;

/// A flat tuple of three to six results, which [`DomainErrors::all`] gathers.
pub(crate) trait Gather {
    /// The values, in the order the results were given.
    type Values;

    fn gather(self) -> Result<Self::Values, DomainErrors>;
}

/// `both(a, both(b, c))`: every error of `a`, then of `b`, then of `c`.
macro_rules! joined {
    ($last:ident) => { $last };
    ($first:ident, $($rest:ident),+) => { DomainErrors::both($first, joined!($($rest),+)) };
}

/// `(a, (b, c))`, the shape `joined!` gives its values back in.
macro_rules! split {
    ($last:ident) => { $last };
    ($first:ident, $($rest:ident),+) => { ($first, split!($($rest),+)) };
}

macro_rules! gather_flat_tuple {
    ($($value:ident: $kind:ident),+) => {
        impl<$($kind),+> Gather for ($(Result<$kind, DomainErrors>,)+) {
            type Values = ($($kind,)+);

            fn gather(self) -> Result<Self::Values, DomainErrors> {
                let ($($value,)+) = self;
                let split!($($value),+) = joined!($($value),+)?;
                Ok(($($value,)+))
            }
        }
    };
}

gather_flat_tuple!(a: A, b: B, c: C);
gather_flat_tuple!(a: A, b: B, c: C, d: D);
gather_flat_tuple!(a: A, b: B, c: C, d: D, e: E);
gather_flat_tuple!(a: A, b: B, c: C, d: D, e: E, f: F);
