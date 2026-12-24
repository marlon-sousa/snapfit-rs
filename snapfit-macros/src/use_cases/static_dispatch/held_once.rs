//! Policy: the implementations a dispatched type holds, each once by its
//! key, a `self::` that starts any of its paths aside, and every other
//! naming of one it holds, spelled otherwise or the same.

use derive_new::new;

use crate::domain::{Respelling, Variant};

/// The implementations, in the order first named, their other spellings, and
/// each time one is named again as it is spelled.
#[derive(new)]
pub(super) struct HeldOnce<T> {
    #[new(default)]
    pub(super) variants: Vec<Variant<T>>,
    #[new(default)]
    pub(super) respelled: Vec<Respelling<T>>,
    #[new(default)]
    pub(super) repeated: Vec<Respelling<T>>,
}

pub(super) fn held_once<'a, T: Clone + 'a>(
    named: impl Iterator<Item = &'a Variant<T>>,
) -> HeldOnce<T> {
    named.fold(HeldOnce::new(), HeldOnce::with)
}

impl<T: Clone> HeldOnce<T> {
    fn with(mut self, variant: &Variant<T>) -> Self {
        let spelling = variant.key.without_self_paths();
        let held = self
            .variants
            .iter()
            .find(|held| held.key.without_self_paths() == spelling);
        match held {
            None => self.variants.push(variant.clone()),
            Some(held) if held.key != variant.key => {
                let respelling = Respelling::new(held.syntax.clone(), variant.syntax.clone());
                self.respelled.push(respelling);
            }
            Some(held) => {
                let repetition = Respelling::new(held.syntax.clone(), variant.syntax.clone());
                self.repeated.push(repetition);
            }
        }
        self
    }
}

#[cfg(test)]
mod tests;
