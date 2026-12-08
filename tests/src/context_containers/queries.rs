//! A search desk whose transients take the query being run, owned: a
//! factory consumes it, and an auto transient clones it for each
//! dependency but the last, which takes the query itself.

use snapfit::container;

/// The query the caller runs, which says how many clones away from the
/// caller's own value it is.
pub struct Query {
    pub text: String,
    pub clones_away: u32,
}

impl Query {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            clones_away: 0,
        }
    }
}

impl Clone for Query {
    fn clone(&self) -> Self {
        Self {
            text: self.text.clone(),
            clones_away: self.clones_away + 1,
        }
    }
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
