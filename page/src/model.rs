//! What the page holds: its address, and the store that the address names, as far as it is read.

use std::collections::BTreeMap;

use dialectic::Tree;
use dialectic::bounds::{Interval, beliefs, next_cells};
use dialectic::store::{History, Trust, history};
use prodrome_data::event::{Actor, Hash};
use prosopon_store::address::{Address, Served, Stores};
use prosopon_store::fetch::Reading;
use prosopon_store::list::Outcome;
use prosopon_store::{Ask, Effect, bounds};

use crate::Msg;
use crate::place::{Place, Reader};

/// The page's address and its store.
#[derive(Clone)]
pub struct Model {
    base: String,
    /// The address, or why it names no place.
    pub place: Result<Place, String>,
    /// The store.
    pub load: Load,
}

/// How far the store is read.
#[derive(Clone)]
pub enum Load {
    /// Its objects are asked for.
    Reading(Box<Reading>),
    /// It cannot be read, in words.
    Failed(String),
    /// It is read: its history, how many objects were left out, and the tree it reads as.
    Held(Box<History>, usize, Result<Box<Shown>, String>),
}

/// A reading of the store, with the beliefs that every view takes from it.
#[derive(Clone)]
pub struct Shown {
    /// The tree.
    pub tree: Tree,
    /// Each claim's belief.
    pub beliefs: BTreeMap<String, Interval>,
    /// Each claim's belief that it holds in the next cell.
    pub next: BTreeMap<String, Interval>,
}

impl Model {
    /// The page at `hash`, served from `base`.
    pub fn open(base: &str, hash: &str) -> (Model, Vec<Effect>) {
        let place = Place::read(hash);
        let (load, asked) = load(base, place.as_ref().ok().and_then(|p| p.reader.store.as_deref()));
        (Model { base: base.to_owned(), place, load }, asked)
    }

    /// The next page, and what it asks for.
    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match (msg, &mut self.load) {
            (Msg::Moved(hash), _) => self.moved(Place::read(&hash)),
            (Msg::Answered(ask, answer), Load::Reading(reading)) => {
                let asked = reading.answered(ask, answer);
                match reading.outcomes().as_deref() {
                    Some([Outcome::Fetched(fetched)]) => {
                        let prints = fetched.held.iter().filter_map(|object| {
                            Some((Hash::new(object.hash.clone()).ok()?, object.text.clone().into_bytes()))
                        });
                        let (history, unread) = history(prints);
                        let left_out = fetched.missing.len() + unread;
                        self.load = Load::Held(Box::new(history), left_out, Err(String::new()));
                        self.reread();
                    }
                    Some([Outcome::Failed(words)]) => self.load = Load::Failed(words.clone()),
                    _ => {}
                }
                asked
            }
            (Msg::Answered(..), Load::Failed(_) | Load::Held(..)) => Vec::new(),
        }
    }

    /// The address moved: another store is fetched, and another way to read the same one reads it again.
    fn moved(&mut self, place: Result<Place, String>) -> Vec<Effect> {
        let was = std::mem::replace(&mut self.place, place).map(|p| p.reader).unwrap_or_default();
        let Ok(Place { reader, .. }) = &self.place else { return Vec::new() };
        if reader.store != was.store {
            let (load, asked) = load(&self.base, reader.store.as_deref());
            self.load = load;
            return asked;
        }
        if *reader != was {
            self.reread();
        }
        Vec::new()
    }

    fn reread(&mut self) {
        if let (Load::Held(history, _, shown), Ok(place)) = (&mut self.load, &self.place) {
            *shown = Shown::read(history, &place.reader).map(Box::new);
        }
    }
}

impl Shown {
    fn read(history: &History, reader: &Reader) -> Result<Shown, String> {
        let untrusted = reader.without.iter().map(|a| Actor::new(a.clone()).map_err(|e| e.to_string()));
        let trust = Trust::except(untrusted.collect::<Result<Vec<_>, _>>()?);
        let tree = dialectic::reading::tree(history, reader.at, &trust).map_err(|e| e.0)?;
        Ok(Shown { beliefs: beliefs(&tree, &BTreeMap::new()), next: next_cells(&tree), tree })
    }
}

/// Asks for the store at `address`, or for the one beside the page.
fn load(base: &str, address: Option<&str>) -> (Load, Vec<Effect>) {
    let address = address.map_or_else(|| format!("{base}store/"), str::to_owned);
    match Address::read(&address, &Served::of(base)).and_then(|store| Stores::new(store, Vec::new())) {
        Err(refused) => (Load::Failed(refused.to_string()), Vec::new()),
        Ok(stores) => {
            let (reading, mut asked) = Reading::begin(&stores);
            asked.push(Effect::Timer { ask: Ask::Deadline, after: bounds::DEADLINE_MS });
            (Load::Reading(Box::new(reading)), asked)
        }
    }
}
