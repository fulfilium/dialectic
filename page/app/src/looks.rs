//! What the person has seen: the presses of "I have seen these", and those that they took back (docs/desk.md, "What is
//! new").
//!
//! A press keeps the heads of the store as it was read, and so everything they rest on: a record that arrives later is
//! new, whatever its date. A take-back names presses. Both are elements of one set that only grows, and two tabs join
//! theirs by union. What counts is the presses that no take-back names, so the order in which the sets come changes
//! nothing.

use std::collections::{BTreeMap, BTreeSet};

use dialectic::store::{History, below};
use prodrome_data::event::Hash;
use serde::{Deserialize, Serialize};

/// Everything that the person said about what they saw.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Looks(BTreeSet<Said>);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "type")]
enum Said {
    /// "I have seen these".
    Seen(Press),
    /// "Show them as new again".
    TakenBack {
        #[serde(with = "names")]
        presses: BTreeSet<Hash>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
struct Press {
    /// The store's address, or none for the one beside the page.
    store: Option<String>,
    /// One more than the presses before it on this store, so that a press after a take-back is another press.
    turn: usize,
    /// The presses that counted when it was made. It holds all that they hold.
    #[serde(with = "names")]
    over: BTreeSet<Hash>,
    /// The heads of the store that those presses do not hold.
    #[serde(with = "names")]
    heads: BTreeSet<Hash>,
}

impl Looks {
    /// Takes in the looks of another tab.
    pub(crate) fn join(&mut self, other: Looks) {
        self.0.extend(other.0);
    }

    /// The person has seen all that `history` holds, which is `store` as it was read.
    pub(crate) fn see(&mut self, store: &Option<String>, history: &History) {
        let held = history.closure(self.heads(store).unwrap_or_default());
        let press = Press {
            store: store.clone(),
            turn: self.presses(store).len(),
            over: self.counted(store).into_keys().collect(),
            heads: history.tips().difference(&held).copied().collect(),
        };
        self.0.insert(Said::Seen(press));
    }

    /// Takes back the last press on `store`, and each other one that was made beside it.
    pub(crate) fn take_back(&mut self, store: &Option<String>) {
        let counted = self.counted(store);
        let under: BTreeSet<&Hash> = counted.values().flat_map(|press| &press.over).collect();
        let presses = counted.keys().filter(|name| !under.contains(name)).copied().collect();
        self.0.insert(Said::TakenBack { presses });
    }

    /// What the person has seen of `store`, of which `history` is what it holds: none before the first press, and after
    /// every press was taken back.
    pub(crate) fn seen(&self, store: &Option<String>, history: &History) -> Option<History> {
        self.heads(store).map(|heads| below(history, heads))
    }

    /// The heads of all that the presses that count hold.
    fn heads(&self, store: &Option<String>) -> Option<BTreeSet<Hash>> {
        let presses = self.presses(store);
        let mut reached: BTreeSet<Hash> = self.counted(store).into_keys().collect();
        if reached.is_empty() {
            return None;
        }
        let mut heads = BTreeSet::new();
        let mut ahead: Vec<Hash> = reached.iter().copied().collect();
        while let Some(press) = ahead.pop().and_then(|name| presses.get(&name)) {
            heads.extend(&press.heads);
            ahead.extend(press.over.iter().filter(|under| reached.insert(**under)));
        }
        Some(heads)
    }

    /// The presses on `store`, each by its name.
    fn presses(&self, store: &Option<String>) -> BTreeMap<Hash, &Press> {
        let presses = self.0.iter().filter_map(|said| match said {
            Said::Seen(press) if press.store == *store => Some((press.name(), press)),
            Said::Seen(_) | Said::TakenBack { .. } => None,
        });
        presses.collect()
    }

    /// The presses on `store` that no take-back names.
    fn counted(&self, store: &Option<String>) -> BTreeMap<Hash, &Press> {
        let back: BTreeSet<&Hash> = self.0.iter().flat_map(Said::takes_back).collect();
        let mut presses = self.presses(store);
        presses.retain(|name, _| !back.contains(name));
        presses
    }
}

impl Said {
    fn takes_back(&self) -> impl Iterator<Item = &Hash> {
        let presses = match self {
            Said::Seen(_) => None,
            Said::TakenBack { presses } => Some(presses),
        };
        presses.into_iter().flatten()
    }
}

impl Press {
    /// The SHA-256 of what it says.
    fn name(&self) -> Hash {
        Hash::of_bytes(&serde_json::to_vec(self).expect("texts and numbers are JSON"))
    }
}

/// A set of names of objects, each as its 64 digits.
mod names {
    use std::collections::BTreeSet;

    use prodrome_data::event::Hash;
    use serde::de::Error;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(names: &BTreeSet<Hash>, to: S) -> Result<S::Ok, S::Error> {
        to.collect_seq(names.iter().map(|name| name.to_hex()))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<BTreeSet<Hash>, D::Error> {
        let names = Vec::<String>::deserialize(from)?;
        names.into_iter().map(|name| Hash::new(name).map_err(D::Error::custom)).collect()
    }
}
