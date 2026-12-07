//! A search desk whose transients take the query being run, owned: a
//! factory consumes it, and an auto transient clones it for each
//! dependency but the last, which takes the query itself.

use std::sync::atomic::{AtomicU32, Ordering};

use snapfit::container;

static CLONES: AtomicU32 = AtomicU32::new(0);

/// The query the caller runs, which counts its own clones.
pub struct Query {
    pub text: String,
    pub clone_number: u32,
}

impl Query {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            clone_number: 0,
        }
    }
}

impl Clone for Query {
    fn clone(&self) -> Self {
        Self {
            text: self.text.clone(),
            clone_number: CLONES.fetch_add(1, Ordering::Relaxed) + 1,
        }
    }
}

/// The clones made so far, for a scenario to compare before and after.
pub fn clones_made() -> u32 {
    CLONES.load(Ordering::Relaxed)
}

pub struct Matcher {
    pub query: Query,
}

pub struct Ranking {
    pub query: Query,
}

pub struct Search {
    pub matcher: Matcher,
    pub ranking: Ranking,
}

impl Search {
    pub fn new(matcher: Matcher, ranking: Ranking) -> Self {
        Self { matcher, ranking }
    }
}

#[container]
pub struct SearchDesk {
    #[transient(context = Query, build = factory)]
    matcher: Matcher,

    #[transient(context = Query, build = factory)]
    ranking: Ranking,

    #[transient(deps = [matcher, ranking], context = Query)]
    search: Search,
}

impl SearchDeskFactories for SearchDesk {
    fn build_matcher(inputs: SearchDeskMatcherInputs) -> Matcher {
        Matcher {
            query: inputs.context,
        }
    }

    fn build_ranking(inputs: SearchDeskRankingInputs) -> Ranking {
        Ranking {
            query: inputs.context,
        }
    }
}
