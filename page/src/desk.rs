//! The application alone on a desktop. It keeps nothing on the device: the address says every window.

use dialectic_app::{Claims, Fetched, Page, Reader, Sheet};
use tiles::{Address, Px, Size};
use tileshost::{Rules, Stage, Standing};

/// The lengths of the desktop, in pixels at the 16px root. A side is comfortable from 320 px high, so that on a phone a
/// window that opens stands under the one it was opened from.
pub const RULES: Rules = Rules {
    measures: tiles::Measures {
        divider: Px(16),
        bar: Px(24),
        names: Px(48),
        easy: Size { w: Px(340), h: Px(320) },
        tight: Size { w: Px(210), h: Px(150) },
        tall: Px(320),
    },
    tap: Px(44),
    keep: 8,
};

/// A desktop of the application, and the stores that its pages name.
pub struct Desk {
    /// The windows.
    pub stage: Stage<Page>,
    /// The data.
    pub claims: Claims,
}

impl Desk {
    /// The desktop of a document that opens at `address`: the list of claims alone, of the store the address names, until
    /// the host says it arrives there.
    pub fn new(address: &str) -> Desk {
        let first = Page::claims(Reader::of(address));
        Desk { stage: Stage::restored(None, &first, RULES), claims: Claims::default() }
    }

    /// Every page that stands in a window.
    fn open(&self) -> Vec<Page> {
        self.stage.drawing().open.iter().filter_map(|name| Page::parse(&name.page)).collect()
    }

    /// What the page at `address` is called over its window.
    pub fn name(&self, address: &str) -> String {
        Page::parse(address).map_or_else(|| "Not there".to_owned(), |page| self.claims.name(&page))
    }

    /// What the page at `address` is told.
    pub fn around(&self, address: &str) -> Option<Sheet> {
        Page::parse(address).map(|page| self.claims.sheet(&page, &self.open()))
    }

    /// Where the page in focus stands.
    pub fn standing(&self) -> Standing {
        self.stage.standing(|list| self.claims.things(list), |page| self.claims.name(page))
    }

    /// The stores to fetch.
    pub fn wanted(&mut self) -> Vec<Option<String>> {
        let open = self.open();
        self.claims.wanted(&open)
    }

    /// Takes in what a fetch gave.
    pub fn fetched(&mut self, fetched: Fetched) {
        self.claims.fetched(fetched);
    }

    /// Sets the room of the desktop, as a host does.
    pub fn room(&mut self, w: u32, h: u32) {
        self.stage.room(Size { w: Px(w), h: Px(h) }, tileshost::HomeStands::Nowhere);
    }
}
