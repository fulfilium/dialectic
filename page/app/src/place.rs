//! A place is what a page shows and how the store is read. Its address, after the `#` of a URL, is
//!
//! ```text
//! /                   what is new, and what runs
//! /micropapers        every micropaper
//! /micropapers/NAME   one of them
//! /beliefs            every claim
//! /beliefs/NAME       one of them
//! /beliefs/NAME/ID    one piece of its evidence
//! /runs/NAME          one run
//! ```
//!
//! and then `?` and any of `store=ADDRESS` (as Prosopon writes one: a URL, or `gh:owner/repo`), `at=INSTANT` and
//! `without=ACTOR`, joined by `&`. With no store it is the one beside the page. A desktop writes its windows after a `~`,
//! so a print holds none.

use std::collections::BTreeSet;
use std::fmt::Write;

use prodrome_fpl::fpl::{Instant, iso, parse_iso};
use tiles::{Address, Application, Home, Px, Shape, Share};
use tileshost::Dressed;

/// How a store is read.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reader {
    /// The store's address, or none for the one beside the page.
    pub store: Option<String>,
    /// The instant it is read at, or none for its last record, as the command line reads it.
    pub at: Option<Instant>,
    /// The writers whose results are only claims.
    pub without: BTreeSet<String>,
}

impl Reader {
    /// The reading that an address says after its `?`, whether or not the rest of it names a place: the first window of a
    /// desktop reads the store its address names. Each part that reads is kept and each other part is left out, so that a
    /// part that does not read never puts the store beside the page in the place of the one the address names.
    pub fn of(address: &str) -> Reader {
        let head = address.split('~').next().unwrap_or(address);
        let query = head.split_once('?').map_or("", |(_, query)| query);
        let mut reader = Reader::default();
        for part in query.split('&') {
            // A part that does not read leaves the reading as it was.
            let _ = reader.take(part);
        }
        reader
    }

    /// The reading of a query whose every part reads.
    fn read(query: &str) -> Option<Reader> {
        let mut reader = Reader::default();
        for part in query.split('&').filter(|part| !part.is_empty()) {
            reader.take(part)?;
        }
        Some(reader)
    }

    /// Takes in one part of a query, and `None` where it does not read.
    fn take(&mut self, part: &str) -> Option<()> {
        let (key, value) = part.split_once('=')?;
        let value = unescaped(value)?;
        match key {
            "store" => self.store = Some(value),
            "at" => self.at = Some(parse_iso(&value).ok()?),
            "without" => _ = self.without.insert(value),
            _ => return None,
        }
        Some(())
    }

    fn query(&self) -> String {
        let store = self.store.iter().map(|store| format!("store={}", escaped(store, "&")));
        let at = self.at.iter().map(|at| format!("at={}", iso(*at)));
        let without = self.without.iter().map(|actor| format!("without={}", escaped(actor, "&")));
        let parts: Vec<String> = store.chain(at).chain(without).collect();
        if parts.is_empty() { String::new() } else { format!("?{}", parts.join("&")) }
    }
}

/// What a page shows. The three that nothing opens are the applications.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sight {
    /// The first page: what is new to the reader, and what runs.
    Today,
    /// The micropapers.
    Micropapers,
    /// One micropaper, by name.
    Micropaper(String),
    /// The claims, each with how sure we are of it.
    Beliefs,
    /// One claim, by name.
    Belief(String),
    /// One piece of a claim's evidence, by name.
    Evidence {
        /// The claim it bears on.
        claim: String,
        /// Its name.
        id: String,
    },
    /// One run, by name.
    Run(String),
}

/// One place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// What it shows.
    pub sight: Sight,
    /// How the store is read.
    pub reader: Reader,
}

impl Page {
    /// The first page, as `reader` reads the store.
    pub fn today(reader: Reader) -> Page {
        Page { sight: Sight::Today, reader }
    }

    /// The claim `name` in the store beside the page, read at its last record.
    pub fn belief(name: &str) -> Page {
        Page { sight: Sight::Belief(name.to_owned()), reader: Reader::default() }
    }

    /// Another page of the same reading.
    pub fn to(&self, sight: Sight) -> Page {
        Page { sight, reader: self.reader.clone() }
    }

    /// The link to this page, as a page of this application writes it.
    pub fn href(&self) -> String {
        format!("#{}", self.print())
    }
}

/// The sorts of page, between two of which a person's line stays where it was put.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The first page.
    Front,
    /// A list.
    List,
    /// A micropaper or a claim.
    Thing,
    /// A piece of evidence or a run: what a number rests on.
    Record,
}

impl tiles::Page for Page {
    type Kind = Kind;

    fn kind(&self) -> Kind {
        match self.sight {
            Sight::Today => Kind::Front,
            Sight::Micropapers | Sight::Beliefs => Kind::List,
            Sight::Micropaper(_) | Sight::Belief(_) => Kind::Thing,
            Sight::Evidence { .. } | Sight::Run(_) => Kind::Record,
        }
    }

    fn shape(&self) -> Shape {
        let least = match self.kind() {
            Kind::List => 300,
            Kind::Front | Kind::Thing | Kind::Record => 360,
        };
        Shape::Flows { least: Px(least) }
    }

    fn share(&self) -> Share {
        match self.kind() {
            Kind::List => Share::ONE,
            Kind::Front | Kind::Thing | Kind::Record => Share::TWO,
        }
    }
}

impl Home for Page {
    fn home(&self) -> Page {
        self.to(match &self.sight {
            Sight::Today | Sight::Run(_) => Sight::Today,
            Sight::Micropapers | Sight::Micropaper(_) => Sight::Micropapers,
            Sight::Beliefs | Sight::Belief(_) => Sight::Beliefs,
            Sight::Evidence { claim, .. } => Sight::Belief(claim.clone()),
        })
    }
}

impl Address for Page {
    fn print(&self) -> String {
        let name = |name: &str| escaped(name, "/?");
        let path = match &self.sight {
            Sight::Today => String::new(),
            Sight::Micropapers => "micropapers".into(),
            Sight::Micropaper(of) => format!("micropapers/{}", name(of)),
            Sight::Beliefs => "beliefs".into(),
            Sight::Belief(of) => format!("beliefs/{}", name(of)),
            Sight::Evidence { claim, id } => format!("beliefs/{}/{}", name(claim), name(id)),
            Sight::Run(of) => format!("runs/{}", name(of)),
        };
        format!("/{path}{}", self.reader.query())
    }

    fn parse(address: &str) -> Option<Page> {
        let address = address.strip_prefix('/')?;
        let (path, query) = address.split_once('?').unwrap_or((address, ""));
        let parts: Vec<&str> = path.split('/').collect();
        let sight = match parts[..] {
            [""] => Sight::Today,
            ["micropapers"] => Sight::Micropapers,
            ["beliefs"] => Sight::Beliefs,
            [_, ""] | [_, _, ""] => return None,
            ["micropapers", name] => Sight::Micropaper(unescaped(name)?),
            ["beliefs", name] => Sight::Belief(unescaped(name)?),
            ["beliefs", claim, id] => Sight::Evidence { claim: unescaped(claim)?, id: unescaped(id)? },
            ["runs", name] => Sight::Run(unescaped(name)?),
            [..] => return None,
        };
        Some(Page { sight, reader: Reader::read(query)? })
    }
}

impl Application for Page {
    const NAME: &'static str = "dialectic";
}

impl Dressed for Page {
    type Leaf = ();

    fn leaf(&self) {}
}

/// `words` with each byte that a browser would change in a fragment, `%`, the desktop's `~`, and each of `marks`
/// written as `%` and two hex digits. A name of letters, digits and punctuation stays as it is.
fn escaped(words: &str, marks: &str) -> String {
    words.bytes().fold(String::new(), |mut all, byte| {
        let plain =
            byte.is_ascii_graphic() && !b"\"#%<>`{}|\\^[]~".contains(&byte) && !marks.as_bytes().contains(&byte);
        if plain {
            all.push(char::from(byte));
        } else {
            let _ = write!(all, "%{byte:02X}");
        }
        all
    })
}

/// `None` for a `%` without two hex digits after it, or bytes that are not UTF-8.
fn unescaped(written: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(written.len());
    let mut rest = written.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let high = char::from(rest.next()?).to_digit(16)?;
            let low = char::from(rest.next()?).to_digit(16)?;
            bytes.push(u8::try_from(high * 16 + low).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok()
}
