//! The address of a page, which is the page's whole state: what it shows, and how the store is read.
//!
//! `#`, `#claims`, `#claim.NAME` or `#evidence.NAME`, then `?` and any of `store=ADDRESS` (as Prosopon writes one: a URL, or
//! `gh:owner/repo`), `at=INSTANT` and `without=ACTOR`, joined by `&`. With no store it is the one beside the page.
//! The part before the `?` holds only what every host passes on in a link to a page.

use std::collections::BTreeSet;
use std::fmt;

use prodrome_fpl::fpl::{Instant, iso, parse_iso};

/// What a page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sight {
    /// The goal, what moved last and the tests to run next.
    Home,
    /// Every claim.
    Claims,
    /// One claim, by name.
    Claim(String),
    /// One piece of evidence, by name.
    Evidence(String),
}

/// How the store is read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reader {
    /// The store's address, or none for the one beside the page.
    pub store: Option<String>,
    /// The instant it is read at, or none for its last record, as the command line reads it.
    pub at: Option<Instant>,
    /// The writers whose results are only claims.
    pub without: BTreeSet<String>,
}

/// One address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// What it shows.
    pub sight: Sight,
    /// How the store is read.
    pub reader: Reader,
}

impl Place {
    /// The place a fragment names, or why it names none.
    pub fn read(hash: &str) -> Result<Place, String> {
        let hash = hash.trim_start_matches('#');
        let (path, query) = hash.split_once('?').unwrap_or((hash, ""));
        let sight = match path.split_once('.') {
            None if path.is_empty() => Sight::Home,
            None if path == "claims" => Sight::Claims,
            Some(("claim", name)) => Sight::Claim(name.to_owned()),
            Some(("evidence", name)) => Sight::Evidence(name.to_owned()),
            _ => return Err(format!("This page has no {path}.")),
        };
        let mut reader = Reader::default();
        for part in query.split('&').filter(|part| !part.is_empty()) {
            match part.split_once('=') {
                Some(("store", store)) => reader.store = Some(store.to_owned()),
                Some(("at", at)) => reader.at = Some(parse_iso(at).map_err(|e| format!("{at}: {}", e.0))?),
                Some(("without", actor)) => _ = reader.without.insert(actor.to_owned()),
                _ => return Err(format!("An address says store, at or without, and not {part}.")),
            }
        }
        Ok(Place { sight, reader })
    }

    /// The address of `sight` under the same reading.
    pub fn to(&self, sight: Sight) -> String {
        Place { sight, reader: self.reader.clone() }.to_string()
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.sight {
            Sight::Home => f.write_str("#")?,
            Sight::Claims => f.write_str("#claims")?,
            Sight::Claim(name) => write!(f, "#claim.{name}")?,
            Sight::Evidence(name) => write!(f, "#evidence.{name}")?,
        }
        let store = self.reader.store.iter().map(|store| format!("store={store}"));
        let at = self.reader.at.iter().map(|at| format!("at={}", iso(*at)));
        let without = self.reader.without.iter().map(|actor| format!("without={actor}"));
        let query: Vec<String> = store.chain(at).chain(without).collect();
        if query.is_empty() { Ok(()) } else { write!(f, "?{}", query.join("&")) }
    }
}
