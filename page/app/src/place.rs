//! A place is what a page shows and how the store is read. Its address, after the `#` of a URL, is
//!
//! ```text
//! /                          the micropapers, the claims and the runs that are going
//! /micropaper.NAME           one micropaper
//! /run.NAME                  one run
//! /claim.NAME                one claim
//! /claim.NAME/evidence.ID    one piece of its evidence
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

/// What a page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sight {
    /// The application's first page: the micropapers, the goal, what moved last, the tests to run next, every claim and the
    /// runs that are going.
    Claims,
    /// One micropaper, by name.
    Micropaper(String),
    /// One run, by name.
    Run(String),
    /// One claim, by name.
    Claim(String),
    /// One piece of a claim's evidence, by name.
    Evidence {
        /// The claim it bears on.
        claim: String,
        /// Its name.
        id: String,
    },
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
    /// The list of claims, as `reader` reads the store.
    pub fn claims(reader: Reader) -> Page {
        Page { sight: Sight::Claims, reader }
    }

    /// The claim `name` in the store beside the page, read at its last record.
    pub fn claim(name: &str) -> Page {
        Page { sight: Sight::Claim(name.to_owned()), reader: Reader::default() }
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
    /// The list.
    Claims,
    /// A claim.
    Claim,
    /// A piece of evidence.
    Evidence,
    /// A micropaper.
    Micropaper,
    /// A run.
    Run,
}

impl tiles::Page for Page {
    type Kind = Kind;

    fn kind(&self) -> Kind {
        match self.sight {
            Sight::Claims => Kind::Claims,
            Sight::Claim(_) => Kind::Claim,
            Sight::Evidence { .. } => Kind::Evidence,
            Sight::Micropaper(_) => Kind::Micropaper,
            Sight::Run(_) => Kind::Run,
        }
    }

    fn shape(&self) -> Shape {
        let least = match self.sight {
            Sight::Claims => 280,
            Sight::Claim(_) | Sight::Evidence { .. } | Sight::Micropaper(_) | Sight::Run(_) => 360,
        };
        Shape::Flows { least: Px(least) }
    }

    fn share(&self) -> Share {
        match self.sight {
            Sight::Claims => Share::ONE,
            Sight::Claim(_) | Sight::Evidence { .. } | Sight::Micropaper(_) | Sight::Run(_) => Share::TWO,
        }
    }
}

impl Home for Page {
    fn home(&self) -> Page {
        match &self.sight {
            Sight::Claims | Sight::Claim(_) | Sight::Micropaper(_) | Sight::Run(_) => self.to(Sight::Claims),
            Sight::Evidence { claim, .. } => self.to(Sight::Claim(claim.clone())),
        }
    }
}

impl Address for Page {
    fn print(&self) -> String {
        let path = match &self.sight {
            Sight::Claims => String::new(),
            Sight::Claim(name) => format!("claim.{}", escaped(name, "/?")),
            Sight::Micropaper(name) => format!("micropaper.{}", escaped(name, "/?")),
            Sight::Run(name) => format!("run.{}", escaped(name, "/?")),
            Sight::Evidence { claim, id } => {
                format!("claim.{}/evidence.{}", escaped(claim, "/?"), escaped(id, "/?"))
            }
        };
        format!("/{path}{}", self.reader.query())
    }

    fn parse(address: &str) -> Option<Page> {
        let address = address.strip_prefix('/')?;
        let (path, query) = address.split_once('?').unwrap_or((address, ""));
        let sight = match path.split_once('.') {
            None if path.is_empty() => Sight::Claims,
            None => return None,
            Some(("claim", rest)) => match rest.split_once("/evidence.") {
                None if rest.contains('/') => return None,
                None => Sight::Claim(unescaped(rest)?),
                Some((claim, id)) => Sight::Evidence { claim: unescaped(claim)?, id: unescaped(id)? },
            },
            Some((_, name)) if name.contains('/') => return None,
            Some(("micropaper", name)) => Sight::Micropaper(unescaped(name)?),
            Some(("run", name)) => Sight::Run(unescaped(name)?),
            Some(_) => return None,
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
