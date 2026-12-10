//! Policy: which fresh values a step joins under `concurrent_build`, and
//! whether its chain joins any. Plays the role of its parent.

use super::fresh_value::is_fresh_value;
use crate::domain::{Gathering, Link};

/// `links`, each async fresh value marked to be joined when there are two
/// or more, since one alone has nothing to overlap with.
pub(super) fn gathered<F>(links: Vec<Link<F>>) -> Vec<Link<F>> {
    let gathering = if links
        .iter()
        .filter(|link| is_async_fresh_value(link))
        .count()
        > 1
    {
        Gathering::Joined
    } else {
        Gathering::InPlace
    };
    links
        .into_iter()
        .map(|link| gathering_of(link, gathering))
        .collect()
}

/// `link` with `gathering` when it is an async fresh value, as it is otherwise.
fn gathering_of<F>(mut link: Link<F>, gathering: Gathering) -> Link<F> {
    if is_async_fresh_value(&link) {
        link.gathering = gathering;
    }
    link
}

/// Whether building one value joins fresh values: its own, or those of a
/// fresh value it receives, at any depth.
pub(super) fn value_gathering<F>(links: &[Link<F>]) -> Gathering {
    if links.iter().any(joins) {
        Gathering::Joined
    } else {
        Gathering::InPlace
    }
}

fn joins<F>(link: &Link<F>) -> bool {
    link.gathering.is_joined() || (is_fresh_value(link) && link.step.value_gathering.is_joined())
}

fn is_async_fresh_value<F>(link: &Link<F>) -> bool {
    is_fresh_value(link) && link.step.value_execution.is_async()
}
