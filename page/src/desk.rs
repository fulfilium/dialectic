//! The application alone on a desktop. The address says every window, and the device keeps what the person has seen.

use components::Application;
use dialectic_app::{Claims, Page, Posted, Reader, Sheet};
use prosopon::Never;
use tiles::{Address, Px, Size};
use tileshost::{Rules, Stage, Step};

/// The lengths of the desktop, in pixels at the 16px root. A side is comfortable from 420 px high, so that on a phone a
/// window that opens covers the one it was opened from, and a page is read whole.
pub const RULES: Rules = Rules {
    measures: tiles::Measures {
        divider: Px(16),
        bar: Px(24),
        names: Px(48),
        easy: Size { w: Px(340), h: Px(420) },
        tight: Size { w: Px(210), h: Px(150) },
        tall: Px(420),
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
    /// Every page that stands in a window.
    fn open_pages(&self) -> Vec<Page> {
        self.stage.drawing().open.iter().filter_map(|name| Page::parse(&name.page)).collect()
    }

    /// The stores to fetch.
    pub fn wanted(&mut self) -> Vec<Option<String>> {
        let open = self.open_pages();
        self.claims.wanted(&open)
    }
}

impl tileshost::Desk for Desk {
    type Page = Page;
    type Told = Sheet;
    type Act = Never;
    type Posted = Posted;

    /// The desktop of a document that opens at `address`: the first page alone, of the store the address names, until the
    /// host says it arrives there.
    fn open(kept: Option<&str>, address: &str) -> Desk {
        let first = Page::today(Reader::of(address));
        Desk { stage: Stage::restored(None, &first, RULES), claims: Claims::open(kept) }
    }

    fn stage(&self) -> &Stage<Page> {
        &self.stage
    }

    fn stage_mut(&mut self) -> &mut Stage<Page> {
        &mut self.stage
    }

    fn name(&self, page: &Page) -> String {
        self.claims.name(page)
    }

    fn told(&self, page: &Page) -> Sheet {
        self.claims.sheet(page, &self.open_pages())
    }

    fn does(&mut self, act: Never) -> Option<Step> {
        match act {}
    }

    fn posted(&mut self, posted: Posted) {
        self.claims.posted(posted);
    }

    fn kept(&self) -> Option<String> {
        Some(self.claims.kept())
    }

    fn things(&self, list: &Page) -> Vec<Page> {
        self.claims.things(list)
    }

    fn applications(&self) -> Vec<Application> {
        self.claims.applications(&self.stage.desktop().focused().reader)
    }
}
