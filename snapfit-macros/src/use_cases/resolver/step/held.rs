//! Policy: the singletons building a value reads, which a transient's
//! provider holds. Plays the role of its parent.

use std::rc::Rc;

use crate::domain::{Lifecycle, Link, Step};

/// Each singleton linked, and each one a linked transient holds, in the
/// order they are first met, once.
pub(super) fn held_by<F>(links: &[Link<F>]) -> Vec<Rc<Step<F>>> {
    links
        .iter()
        .flat_map(singletons_behind)
        .fold(Vec::new(), add_once)
}

fn singletons_behind<F>(link: &Link<F>) -> Vec<Rc<Step<F>>> {
    match link.step.lifecycle {
        Lifecycle::Singleton => vec![Rc::clone(&link.step)],
        Lifecycle::Transient => link.step.held.clone(),
    }
}

fn add_once<F>(mut held: Vec<Rc<Step<F>>>, step: Rc<Step<F>>) -> Vec<Rc<Step<F>>> {
    if !held.iter().any(|kept| Rc::ptr_eq(kept, &step)) {
        held.push(step);
    }
    held
}
