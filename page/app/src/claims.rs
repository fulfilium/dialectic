//! The application's data: the stores that its pages name, as far as they are read. Everything a program asks of a page
//! is a function of this and the page.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use components::{Application, Count, Panel};
use dialectic::Weighed;
use dialectic::context::Exhibit;
use dialectic::news::News;
use dialectic::store::{History, Trust, history};
use dialectic::words;
use prodrome_data::event::{Actor, Hash};
use prodrome_fpl::fpl::Instant;
use serde::{Deserialize, Serialize};

use crate::looks::Looks;
use crate::place::{Page, Reader, Sight};

/// What comes to a program from its pages and from the browser.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Posted {
    /// What the fetch of a store gave.
    Fetched(Fetched),
    /// The person pressed "I have seen these".
    Seen {
        /// The store whose records they have seen, all that this page holds of it.
        store: Option<String>,
    },
    /// The person pressed "Show them as new again".
    TakenBack {
        /// The store.
        store: Option<String>,
    },
    /// What another tab of this browser has kept.
    Kept {
        /// Its looks.
        looks: Looks,
    },
}

/// What a store's fetch gave, which [`crate::Fetch`] posts to its program.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fetched {
    /// The store's address, or none for the one beside the page.
    pub store: Option<String>,
    /// What came of it.
    pub came: Came,
}

/// What came of a fetch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Came {
    /// The objects, each with the hash that names it, and how many the host did not serve.
    Objects {
        /// Each object's hash and print.
        objects: Vec<(String, String)>,
        /// How many the host did not serve.
        missing: usize,
    },
    /// The store cannot be read, in words.
    Failed {
        /// Why.
        words: String,
    },
}

enum Store {
    Asked,
    Held(Box<History>, usize),
    Failed(String),
}

/// A store as one reading has it.
pub(crate) enum Read {
    Coming,
    Failed(String),
    /// What it says, and how many of its objects were left out.
    Held(Rc<Weighed>, usize),
}

/// What a held store says, or why it cannot be read.
type Reading = Result<Rc<Weighed>, String>;

/// The stores that pages name.
#[derive(Default)]
pub struct Claims {
    stores: BTreeMap<Option<String>, Store>,
    /// What each reading of a held store says, which is worked out once: a store does not change once it is fetched.
    read: RefCell<BTreeMap<Reader, Reading>>,
    /// What the person has said they saw.
    looks: Looks,
    /// What each reading of a held store said as the person had seen it, or none where they have seen nothing.
    seen: RefCell<BTreeMap<Reader, Option<Reading>>>,
}

impl Claims {
    /// No store yet, and the looks that [`Claims::kept`] gave this device before. What does not read is none.
    pub fn open(kept: Option<&str>) -> Claims {
        let looks = kept.and_then(|kept| serde_json::from_str(kept).ok()).unwrap_or_default();
        Claims { looks, ..Claims::default() }
    }

    /// What the device keeps.
    pub fn kept(&self) -> String {
        serde_json::to_string(&self.looks).expect("texts and numbers are JSON")
    }

    /// Takes in what was posted.
    pub fn posted(&mut self, posted: Posted) {
        self.seen.borrow_mut().clear();
        match posted {
            Posted::Fetched(fetched) => self.fetched(fetched),
            Posted::Seen { store } => {
                if let Some(Store::Held(history, _)) = self.stores.get(&store) {
                    self.looks.see(&store, history);
                }
            }
            Posted::TakenBack { store } => self.looks.take_back(&store),
            Posted::Kept { looks } => self.looks.join(looks),
        }
    }

    /// What `now`, which `reader` reads, says that it did not say as the person had seen it, and the date of the last record
    /// that they had seen.
    pub(crate) fn news(&self, reader: &Reader, now: &Weighed) -> Result<(Option<Instant>, News), String> {
        let Some(Store::Held(history, _)) = self.stores.get(&reader.store) else {
            unreachable!("`now` is a reading of this store")
        };
        let mut seen = self.seen.borrow_mut();
        let then = seen
            .entry(reader.clone())
            .or_insert_with(|| self.looks.seen(&reader.store, history).map(|seen| weighed(&seen, reader)));
        match then {
            None => Ok((None, News::of(None, now))),
            Some(Ok(then)) => Ok((Some(then.tree.at), News::of(Some(then), now))),
            Some(Err(words)) => Err(words.clone()),
        }
    }

    /// The stores that `pages` name and that nobody has asked for, each once: the program mounts a [`crate::Fetch`] for
    /// each.
    pub fn wanted<'a>(&mut self, pages: impl IntoIterator<Item = &'a Page>) -> Vec<Option<String>> {
        let mut wanted = Vec::new();
        for page in pages {
            let store = &page.reader.store;
            if !self.stores.contains_key(store) {
                self.stores.insert(store.clone(), Store::Asked);
                wanted.push(store.clone());
            }
        }
        wanted
    }

    /// Takes in what a fetch gave.
    fn fetched(&mut self, fetched: Fetched) {
        let store = match fetched.came {
            Came::Failed { words } => Store::Failed(words),
            Came::Objects { objects, missing } => {
                let prints =
                    objects.into_iter().filter_map(|(hash, text)| Some((Hash::new(hash).ok()?, text.into_bytes())));
                let (history, unread) = history(prints);
                Store::Held(Box::new(history), missing + unread)
            }
        };
        self.read.borrow_mut().retain(|reader, _| reader.store != fetched.store);
        self.stores.insert(fetched.store, store);
    }

    pub(crate) fn read(&self, reader: &Reader) -> Read {
        match self.stores.get(&reader.store) {
            None | Some(Store::Asked) => Read::Coming,
            Some(Store::Failed(words)) => Read::Failed(words.clone()),
            Some(Store::Held(history, left_out)) => {
                let mut read = self.read.borrow_mut();
                match read.entry(reader.clone()).or_insert_with(|| weighed(history, reader)) {
                    Ok(weighed) => Read::Held(Rc::clone(weighed), *left_out),
                    Err(words) => Read::Failed(words.clone()),
                }
            }
        }
    }

    /// What `page` is called over its window and in a list of pages: its title, cut short (`words::short`).
    pub fn name(&self, page: &Page) -> String {
        words::short(&self.title(page))
    }

    /// The title of `page`. While its store is not read, it is what its address names.
    pub fn title(&self, page: &Page) -> String {
        let read = match self.read(&page.reader) {
            Read::Held(read, _) => Some(read),
            Read::Coming | Read::Failed(_) => None,
        };
        match &page.sight {
            Sight::Today => "Today".to_owned(),
            Sight::Micropapers => "Micropapers".to_owned(),
            Sight::Beliefs => "Beliefs".to_owned(),
            Sight::Micropaper(name) => {
                let micropaper = read.as_ref().and_then(|read| read.tree.micropapers.get(name));
                micropaper.map_or_else(|| name.clone(), |micropaper| words::sentence(micropaper.title.as_str()))
            }
            Sight::Run(name) => format!("Run {name}"),
            Sight::Belief(name) => {
                let claim = read.as_ref().and_then(|read| read.tree.claims.get(name));
                claim.map_or_else(|| name.clone(), |claim| words::title(name, claim))
            }
            Sight::Evidence { id, .. } => {
                let exhibit = read.as_ref().and_then(|read| Exhibit::of(read, id));
                exhibit.map_or_else(|| id.clone(), |exhibit| words::named(exhibit.evidence))
            }
        }
    }

    /// The things of a list, in the order that it shows them: the latest micropaper first, and the claims that moved since
    /// the person looked before the others.
    pub fn things(&self, list: &Page) -> Vec<Page> {
        let Read::Held(read, _) = self.read(&list.reader) else { return Vec::new() };
        match &list.sight {
            Sight::Micropapers => {
                read.micropapers.iter().map(|dated| list.to(Sight::Micropaper(dated.name.clone()))).collect()
            }
            Sight::Beliefs => {
                let moved = self.news(&list.reader, &read).map_or(Vec::new(), |(_, news)| news.moved);
                let moved: Vec<&String> = moved.iter().map(|change| &change.claim).collect();
                let others = read.by_usefulness.iter().filter(|name| !moved.contains(name));
                moved.iter().copied().chain(others).map(|name| list.to(Sight::Belief(name.clone()))).collect()
            }
            Sight::Today | Sight::Micropaper(_) | Sight::Belief(_) | Sight::Evidence { .. } | Sight::Run(_) => {
                Vec::new()
            }
        }
    }

    /// The applications of a desktop that holds this one alone: the first page, and each list that holds something. The
    /// micropapers have the count of those that are new, and nothing else here waits for the person.
    pub fn applications(&self, reader: &Reader) -> Vec<Application> {
        let today = Page::today(reader.clone());
        let new = match self.read(reader) {
            Read::Held(read, _) => self.news(reader, &read).map_or(0, |(_, news)| news.micropapers.len()),
            Read::Coming | Read::Failed(_) => 0,
        };
        let lists = [(Sight::Micropapers, new), (Sight::Beliefs, 0)].map(|(sight, new)| (today.to(sight), new));
        let lists = lists.iter().filter(|(list, _)| !self.things(list).is_empty()).map(|(list, new)| Application {
            name: self.name(list),
            href: list.href(),
            // The bar names an application only where its panel can hold things. This one holds none.
            panel: Panel::Things {
                count: match new {
                    0 => Count { shown: String::new(), said: String::new() },
                    new => Count { shown: new.to_string(), said: format!("{new} new") },
                },
                things: Vec::new(),
            },
        });
        let first = Application { name: self.name(&today), href: today.href(), panel: Panel::None };
        std::iter::once(first).chain(lists).collect()
    }
}

/// The history as `reader` reads it.
fn weighed(history: &History, reader: &Reader) -> Reading {
    let untrusted = reader.without.iter().map(|a| Actor::new(a.clone()).map_err(|e| e.to_string()));
    let trust = Trust::except(untrusted.collect::<Result<Vec<_>, _>>()?);
    dialectic::reading::tree(history, reader.at, &trust).map(|tree| Rc::new(Weighed::of(tree))).map_err(|e| e.0)
}
