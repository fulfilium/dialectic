//! The application's data: the stores that its pages name, as far as they are read. Everything a program asks of a page
//! is a function of this and the page.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use dialectic::Weighed;
use dialectic::context::Exhibit;
use dialectic::store::{History, Trust, history};
use dialectic::words;
use prodrome_data::event::{Actor, Hash};
use serde::{Deserialize, Serialize};

use crate::place::{Page, Reader, Sight};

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
}

impl Claims {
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
    pub fn fetched(&mut self, fetched: Fetched) {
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

    /// What `page` is called: over its window, and as its title. While its store is not read, it is called by what its
    /// address names.
    pub fn name(&self, page: &Page) -> String {
        let read = match self.read(&page.reader) {
            Read::Held(read, _) => Some(read),
            Read::Coming | Read::Failed(_) => None,
        };
        match &page.sight {
            Sight::Claims if read.as_ref().is_some_and(|read| !read.micropapers.is_empty()) => {
                "What we found".to_owned()
            }
            Sight::Claims => "What we believe".to_owned(),
            Sight::Micropaper(name) => {
                let micropaper = read.as_ref().and_then(|read| read.tree.micropapers.get(name));
                micropaper.map_or_else(|| name.clone(), |micropaper| words::sentence(micropaper.title.as_str()))
            }
            Sight::Run(name) => format!("Run {name}"),
            Sight::Claim(name) => {
                let claim = read.as_ref().and_then(|read| read.tree.claims.get(name));
                claim.map_or_else(|| name.clone(), |claim| words::title(name, claim))
            }
            Sight::Evidence { id, .. } => {
                let exhibit = read.as_ref().and_then(|read| Exhibit::of(read, id));
                exhibit.map_or_else(|| id.clone(), |exhibit| words::named(exhibit.evidence))
            }
        }
    }

    /// The things of a list, in the order that ↑ and ↓ turn them: every claim, the most useful first. No other page is a
    /// list.
    pub fn things(&self, list: &Page) -> Vec<Page> {
        match (&list.sight, self.read(&list.reader)) {
            (Sight::Claims, Read::Held(read, _)) => {
                read.by_usefulness.iter().map(|name| list.to(Sight::Claim(name.clone()))).collect()
            }
            (Sight::Claims, Read::Coming | Read::Failed(_))
            | (Sight::Claim(_) | Sight::Evidence { .. } | Sight::Micropaper(_) | Sight::Run(_), _) => Vec::new(),
        }
    }
}

/// The history as `reader` reads it.
fn weighed(history: &History, reader: &Reader) -> Result<Rc<Weighed>, String> {
    let untrusted = reader.without.iter().map(|a| Actor::new(a.clone()).map_err(|e| e.to_string()));
    let trust = Trust::except(untrusted.collect::<Result<Vec<_>, _>>()?);
    dialectic::reading::tree(history, reader.at, &trust).map(|tree| Rc::new(Weighed::of(tree))).map_err(|e| e.0)
}
