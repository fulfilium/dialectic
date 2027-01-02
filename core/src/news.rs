//! What is new to a reader: the difference between what a store says and what it said as they had seen it (docs/desk.md,
//! "What is new"). The earlier reading is one of the records that they had seen (`store::below`), and not of an instant:
//! a record that arrived after they looked is new, whatever its date.

use crate::record::Kind;
use crate::weighed::Weighed;
use crate::words::chance;

/// What a reading says that an earlier one did not.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct News {
    /// The micropapers that the earlier reading does not hold as they are, by name, the latest first. One that was written
    /// again is among them.
    pub micropapers: Vec<String>,
    /// The claims tested directly whose belief is another number, the one that moved most first. A claim made of others
    /// is left out, because it moves only as its parts do.
    pub moved: Vec<Change>,
}

/// A claim, and how far its belief has gone.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// Its name.
    pub claim: String,
    /// What the belief was: in the earlier reading, or as it was stated where that came later.
    pub was: f64,
    /// What it is.
    pub now: f64,
}

impl News {
    /// What `now` says that `then` did not, and everything that `now` says for a reader who has seen nothing. Two beliefs
    /// that a page writes as one number are no news.
    pub fn of(then: Option<&Weighed>, now: &Weighed) -> News {
        let same = |then: &Weighed, name: &String| then.tree.micropapers.get(name) == now.tree.micropapers.get(name);
        let names = now.micropapers.iter().map(|dated| &dated.name);
        let micropapers = names.filter(|name| then.is_none_or(|then| !same(then, name))).cloned().collect();
        let mut moved: Vec<Change> = now
            .claims
            .iter()
            .filter_map(|(name, numbers)| {
                let Kind::Leaf(leaf) = &now.tree.claims[name].kind else { return None };
                // A claim tested directly has one belief, so both ends of its interval are it.
                let before = then.and_then(|then| then.claims.get(name)).map_or(leaf.prior.p, |then| then.belief.low);
                let change = Change { claim: name.clone(), was: before, now: numbers.belief.low };
                (chance(change.was) != chance(change.now)).then_some(change)
            })
            .collect();
        let far = |change: &Change| (change.now - change.was).abs();
        moved.sort_by(|a, b| far(b).total_cmp(&far(a)));
        News { micropapers, moved }
    }

    /// Whether nothing is new.
    pub fn is_empty(&self) -> bool {
        self.micropapers.is_empty() && self.moved.is_empty()
    }
}
