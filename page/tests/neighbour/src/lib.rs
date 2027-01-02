//! Another program, invented: a notebook about a house, with one page of text that names a claim. It puts the claims of a
//! dialectic store on its desktop beside its own page, and this file is all it writes in Rust to do that.
#![forbid(unsafe_code)]

mod text;

use dialectic_app::{Claims, Posted, Sheet};
use prosopon::Never;
use serde::Serialize;
use tiles::{Address, Application, Home, Px, Shape, Share, Size};
use tileshost::{Applications, Dressed, Rules, Stage, Step};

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
    fn open_pages(&self) -> Vec<Screen> {
        self.stage.drawing().open.iter().filter_map(|name| Screen::parse(&name.page)).collect()
    }

    fn claim_pages(&self) -> Vec<dialectic_app::Page> {
        let pages = self.open_pages().into_iter().filter_map(|page| match page {
            Screen::Dialectic(page) => Some(page),
            Screen::Notes(_) => None,
        });
        pages.collect()
    }

    fn notes(&self) -> Around {
        let named = dialectic_app::Page::belief(NAMED);
        Around {
            text: vec![
                "The meter was read again on Monday, and the hall is still a degree colder than the other rooms."
                    .to_owned(),
                "Before we buy a second sensor we should settle one thing we believe:".to_owned(),
            ],
            named: Named {
                words: "how many days in the house are enough".to_owned(),
                behind: self.claims.title(&named),
                href: tileshost::mention(&named),
            },
        }
    }

    /// The stores to fetch: those of the claims that stand in a window, and of the claim the text names.
    pub fn wanted(&mut self) -> Vec<Option<String>> {
        let mut pages = self.claim_pages();
        pages.push(dialectic_app::Page::belief(NAMED));
        self.claims.wanted(&pages)
    }
}

impl tileshost::Desk for Desk {
    type Page = Screen;
    type Told = Told;
    type Act = Never;
    type Posted = Posted;

    /// The desktop of a document: the notebook alone, until the host says where it arrives.
    fn open(kept: Option<&str>, _: &str) -> Desk {
        Desk { stage: Stage::restored(None, &Screen::from(Notebook), RULES), claims: Claims::open(kept) }
    }

    fn stage(&self) -> &Stage<Screen> {
        &self.stage
    }

    fn stage_mut(&mut self) -> &mut Stage<Screen> {
        &mut self.stage
    }

    fn name(&self, page: &Screen) -> String {
        match page {
            Screen::Notes(_) => "Field notes".to_owned(),
            Screen::Dialectic(page) => self.claims.name(page),
        }
    }

    fn told(&self, page: &Screen) -> Told {
        match page {
            Screen::Notes(_) => Told::Notes(self.notes()),
            Screen::Dialectic(page) => Told::Dialectic(self.claims.sheet(page, &self.claim_pages())),
        }
    }

    fn does(&mut self, act: Never) -> Option<Step> {
        match act {}
    }

    fn posted(&mut self, posted: Posted) {
        self.claims.posted(posted);
    }

    /// The device keeps what the person has seen of the claims.
    fn kept(&self) -> Option<String> {
        Some(self.claims.kept())
    }

    fn things(&self, list: &Screen) -> Vec<Screen> {
        match list {
            Screen::Notes(_) => Vec::new(),
            Screen::Dialectic(list) => self.claims.things(list).into_iter().map(Screen::from).collect(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use crate::{Desk, Text};

    viewtree::export_element!(NotesPage = Text);
    viewtree::export_element!(ClaimsPage = dialectic_app::Shown);
    viewtree::export_element!(ClaimsStore = dialectic_app::Fetch);
    viewtree::export_element!(BarPage = tileshost::Bar<prosopon::Never>);
    tileshost::door!(NotesDesk = Desk);

    #[wasm_bindgen::prelude::wasm_bindgen]
    impl NotesDesk {
        /// The flags of a `Fetch` for each store that is wanted and not yet asked for, as a list.
        pub fn wanted(&mut self, base: &str) -> String {
            dialectic_app::wanted(base, self.0.desk_mut().wanted())
        }
    }
}
