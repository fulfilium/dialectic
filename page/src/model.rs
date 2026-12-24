//! What the page holds: its address, and the store that the address names, as far as it is read.

use std::rc::Rc;

use dialectic::Weighed;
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
    /// How `load` is read: as the last address that named a place says.
    reader: Reader,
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
    /// It is read: its history, how many objects were left out, and what it says. Neither the history nor what it says
    /// changes once made, so the copies of the model that the runtime makes share them.
    Held(Rc<History>, usize, Result<Rc<Weighed>, String>),
}

impl Model {
    /// The page at `hash`, served from `base`.
    pub fn open(base: &str, hash: &str) -> (Model, Vec<Effect>) {
        let place = Place::read(hash);
        let reader = place.as_ref().map(|p| p.reader.clone()).unwrap_or_default();
        let (load, asked) = load(base, reader.store.as_deref());
        (Model { base: base.to_owned(), place, reader, load }, asked)
    }

    /// The next page, and what it asks for.
    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match (msg, &mut self.load) {
            (Msg::Moved(hash), _) => self.moved(Place::read(&hash)),
            (Msg::Copied(text), _) => vec![Effect::Copy { text }],
            (Msg::Answered(ask, answer), Load::Reading(reading)) => {
                let asked = reading.answered(ask, answer);
                match reading.outcomes().as_deref() {
                    Some([Outcome::Fetched(fetched)]) => {
                        let prints = fetched.held.iter().filter_map(|object| {
                            Some((Hash::new(object.hash.clone()).ok()?, object.text.clone().into_bytes()))
                        });
                        let (history, unread) = history(prints);
                        let left_out = fetched.missing.len() + unread;
                        let read = weighed(&history, &self.reader);
                        self.load = Load::Held(Rc::new(history), left_out, read);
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
        self.place = place;
        let Ok(Place { reader, .. }) = &self.place else { return Vec::new() };
        if *reader == self.reader {
            return Vec::new();
        }
        let was = std::mem::replace(&mut self.reader, reader.clone());
        if self.reader.store != was.store {
            let (load, asked) = load(&self.base, self.reader.store.as_deref());
            self.load = load;
            return asked;
        }
        if let Load::Held(history, _, read) = &mut self.load {
            *read = weighed(history, &self.reader);
        }
        Vec::new()
    }
}

/// The history as `reader` reads it.
fn weighed(history: &History, reader: &Reader) -> Result<Rc<Weighed>, String> {
    let untrusted = reader.without.iter().map(|a| Actor::new(a.clone()).map_err(|e| e.to_string()));
    let trust = Trust::except(untrusted.collect::<Result<Vec<_>, _>>()?);
    dialectic::reading::tree(history, reader.at, &trust).map(|tree| Rc::new(Weighed::of(tree))).map_err(|e| e.0)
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
