//! The application's data: the stores that its pages name, as far as they are read. Everything a program asks of a page
//! is a function of this and the page.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use components::{Application, Count, Listed, Panel};
use dialectic::Weighed;
use dialectic::context::Exhibit;
use dialectic::news::News;
use dialectic::store::{History, Trust, history};
use dialectic::words;
use prodrome_data::event::{Actor, Hash};
use prodrome_fpl::fpl::{Instant, iso, parse_iso};
use prodrome_json::{At, FromJson, Refused};
use serde::{Deserialize, Serialize};

use crate::place::{Page, Reader, Sight};

/// What comes to a program from its pages and from the browser.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Posted {
    /// What the fetch of a store gave.
    Fetched(Fetched),
    /// The person pressed "I have seen these".
    Seen {
        /// What they had seen.
        look: Look,
    },
    /// What another tab of this browser has kept.
    Kept {
        /// Its looks.
        looks: BTreeSet<Look>,
    },
}

/// One press of "I have seen these": the person has seen all that this store says up to this instant, which is the one it
/// was read at, and not the hour of the press.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, FromJson)]
pub struct Look {
    /// The store's address, or none for the one beside the page.
    pub store: Option<String>,
    /// The instant.
    pub at: Until,
}

/// An instant up to which everything was seen, written as a store writes one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct Until(pub Instant);

impl From<Until> for String {
    fn from(Until(at): Until) -> String {
        iso(at)
    }
}

impl TryFrom<String> for Until {
    type Error = String;

    fn try_from(written: String) -> Result<Until, String> {
        parse_iso(&written).map(Until).map_err(|e| e.to_string())
    }
}

impl FromJson for Until {
    fn read(at: At<'_>) -> Result<Until, Refused> {
        Until::try_from(at.str()?.to_owned()).map_err(|e| Refused::message(&e))
    }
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

/// The stores that pages name.
#[derive(Default)]
pub struct Claims {
    stores: BTreeMap<Option<String>, Store>,
    /// What each reading of a held store says, which is worked out once: a store does not change once it is fetched.
    read: RefCell<BTreeMap<Reader, Result<Rc<Weighed>, String>>>,
    /// What the person has said they saw. It only grows, so two tabs or two devices that each hold some of it agree once
    /// each has the other's.
    looks: BTreeSet<Look>,
}

impl Claims {
    /// No store yet, and the looks that [`Claims::kept`] gave this device before. What does not read is no look.
    pub fn open(kept: Option<&str>) -> Claims {
        let looks = kept.and_then(|kept| serde_json::from_str(kept).ok()).unwrap_or_default();
        Claims { looks, ..Claims::default() }
    }

    /// What the device keeps.
    pub fn kept(&self) -> String {
        serde_json::to_string(&self.looks).expect("looks are texts")
    }

    /// Takes in what was posted.
    pub fn posted(&mut self, posted: Posted) {
        match posted {
            Posted::Fetched(fetched) => self.fetched(fetched),
            Posted::Seen { look } => self.looks.extend([look]),
            Posted::Kept { looks } => self.looks.extend(looks),
        }
    }

    /// The latest instant up to which the person has seen what `store` says.
    fn looked(&self, store: &Option<String>) -> Option<Instant> {
        self.looks.iter().filter(|look| look.store == *store).map(|look| look.at.0).max()
    }

    /// What a reading says that it did not say when the person looked last, and when that was.
    pub(crate) fn news(&self, reader: &Reader, now: &Weighed) -> Result<(Option<Instant>, News), String> {
        let Some(looked) = self.looked(&reader.store) else { return Ok((None, News::of(None, now))) };
        // A reading of the past holds nothing that was written after it, so a later look has seen it all.
        let at = looked.min(now.tree.at);
        match self.read(&Reader { at: Some(at), ..reader.clone() }) {
            Read::Held(then, _) => Ok((Some(at), News::of(Some(&then), now))),
            Read::Failed(words) => Err(words),
            Read::Coming => unreachable!("`now` is a reading of this store"),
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

    /// The names of the bar at the bottom, for a desktop of this application alone: the first page, and each list that
    /// holds something.
    pub fn applications(&self, reader: &Reader) -> Vec<Application> {
        let today = Page::today(reader.clone());
        let lists = [Sight::Micropapers, Sight::Beliefs].map(|sight| today.to(sight));
        let lists = lists.iter().filter_map(|list| {
            let things = self.things(list);
            let count = things.len();
            let few = things.iter().take(FEW_AT_HOME).map(|page| Listed { name: self.name(page), href: page.href() });
            let few = few.collect();
            (count > 0).then(|| Application {
                name: self.name(list),
                href: list.href(),
                panel: Panel::Things {
                    count: Count { shown: count.to_string(), said: format!("{count} in all") },
                    things: few,
                },
            })
        });
        let first = Application { name: self.name(&today), href: today.href(), panel: Panel::None };
        std::iter::once(first).chain(lists).collect()
    }

    /// The look that a person has who saw all of `read`.
    pub(crate) fn look(reader: &Reader, read: &Weighed) -> Look {
        Look { store: reader.store.clone(), at: Until(read.tree.at) }
    }
}

/// How many of its things a list shows at home.
const FEW_AT_HOME: usize = 3;

/// The history as `reader` reads it.
fn weighed(history: &History, reader: &Reader) -> Result<Rc<Weighed>, String> {
    let untrusted = reader.without.iter().map(|a| Actor::new(a.clone()).map_err(|e| e.to_string()));
    let trust = Trust::except(untrusted.collect::<Result<Vec<_>, _>>()?);
    dialectic::reading::tree(history, reader.at, &trust).map(|tree| Rc::new(Weighed::of(tree))).map_err(|e| e.0)
}
