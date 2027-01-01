//! Another program, invented: a notebook about a house, with one page of text that names a claim. It puts the claims of a
//! dialectic store on its desktop beside its own page, and this file is all it writes in Rust to do that.
#![forbid(unsafe_code)]

mod text;

use dialectic_app::{Claims, Fetched, Sheet};
use serde::Serialize;
use tiles::{Address, Application, Home, Px, Shape, Share, Size};
use tileshost::{Applications, Dressed, Rules, Stage, Standing};

pub use text::{Around, Named, Text};

/// The claim that the notebook's text names.
pub const NAMED: &str = "few_real_days";

/// The notebook's one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notebook;

impl tiles::Page for Notebook {
    type Kind = ();

    fn kind(&self) {}

    fn shape(&self) -> Shape {
        Shape::Flows { least: Px(300) }
    }

    fn share(&self) -> Share {
        Share::ONE
    }
}

impl Home for Notebook {
    fn home(&self) -> Notebook {
        Notebook
    }
}

impl Address for Notebook {
    fn print(&self) -> String {
        "/".into()
    }

    fn parse(address: &str) -> Option<Notebook> {
        (address == "/").then_some(Notebook)
    }
}

impl Application for Notebook {
    const NAME: &'static str = "notes";
}

impl Dressed for Notebook {
    type Leaf = ();

    fn leaf(&self) {}
}

/// The pages of the desktop: the notebook's, and the claims'.
#[derive(Debug, Clone, PartialEq, Eq, Applications)]
pub enum Screen {
    Notes(Notebook),
    Dialectic(dialectic_app::Page),
}

const RULES: Rules = Rules {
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

/// What a page is told.
#[derive(Serialize)]
#[serde(untagged)]
pub enum Told {
    Notes(Around),
    Dialectic(Sheet),
}

/// The desktop of the notebook.
pub struct Desk {
    pub stage: Stage<Screen>,
    claims: Claims,
}

impl Desk {
    /// The desktop of a document: the notebook alone, until the host says where it arrives.
    pub fn new(_address: &str) -> Desk {
        Desk { stage: Stage::restored(None, &Screen::from(Notebook), RULES), claims: Claims::default() }
    }

    fn open(&self) -> Vec<Screen> {
        self.stage.drawing().open.iter().filter_map(|name| Screen::parse(&name.page)).collect()
    }

    fn claim_pages(&self) -> Vec<dialectic_app::Page> {
        let pages = self.open().into_iter().filter_map(|page| match page {
            Screen::Dialectic(page) => Some(page),
            Screen::Notes(_) => None,
        });
        pages.collect()
    }

    fn called(&self, page: &Screen) -> String {
        match page {
            Screen::Notes(_) => "Field notes".to_owned(),
            Screen::Dialectic(page) => self.claims.name(page),
        }
    }

    /// What the page at `address` is called over its window.
    pub fn name(&self, address: &str) -> String {
        Screen::parse(address).map_or_else(|| "Not there".to_owned(), |page| self.called(&page))
    }

    /// What the page at `address` is told.
    pub fn around(&self, address: &str) -> Option<Told> {
        Some(match Screen::parse(address)? {
            Screen::Notes(_) => Told::Notes(self.notes()),
            Screen::Dialectic(page) => Told::Dialectic(self.claims.sheet(&page, &self.claim_pages())),
        })
    }

    fn notes(&self) -> Around {
        let named = dialectic_app::Page::claim(NAMED);
        Around {
            text: vec![
                "The meter was read again on Monday, and the hall is still a degree colder than the other rooms."
                    .to_owned(),
                "Before we buy a second sensor we should settle one thing we believe:".to_owned(),
            ],
            named: Named {
                words: "how many days in the house are enough".to_owned(),
                behind: self.claims.name(&named),
                href: tileshost::mention(&named),
            },
        }
    }

    /// Where the page in focus stands.
    pub fn standing(&self) -> Standing {
        let things = |list: &Screen| match list {
            Screen::Notes(_) => Vec::new(),
            Screen::Dialectic(list) => self.claims.things(list).into_iter().map(Screen::from).collect(),
        };
        self.stage.standing(things, |page| self.called(page))
    }

    /// The stores to fetch: those of the claims that stand in a window, and of the claim the text names.
    pub fn wanted(&mut self) -> Vec<Option<String>> {
        let mut pages = self.claim_pages();
        pages.push(dialectic_app::Page::claim(NAMED));
        self.claims.wanted(&pages)
    }

    /// Takes in what a fetch gave.
    pub fn fetched(&mut self, fetched: Fetched) {
        self.claims.fetched(fetched);
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use crate::{Desk, Text};

    viewtree::export_element!(NotesPage = Text);
    viewtree::export_element!(ClaimsPage = dialectic_app::Shown);
    viewtree::export_element!(ClaimsStore = dialectic_app::Fetch);
    viewtree::export_element!(BarPage = dialectic_app::Bar);

    dialectic_app::door!(NotesDesk, Desk, |_| tileshost::HomeStands::Nowhere);
}
