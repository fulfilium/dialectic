//! The desktop of one project, and the two things that he writes on it: what he has seen, and his answers.

use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;

use components::{Application, Count, Listed, Panel};
use prodrome_json::FromJson;
use prosopon::Never;
use serde::{Deserialize, Serialize};
use tiles::{Address, Px, Saved, Size};
use tileshost::{Rules, Stage, Step};

use crate::page::Page;
use crate::sheet::{At, INVENTED, REAL, Sheet};

/// What the application can do from the line at the bottom: nothing beside what the desktop does.
pub type Act = Never;

/// Which project a page is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, FromJson)]
pub enum Project {
    Real,
    Invented,
}

impl Project {
    pub fn sheet(self) -> &'static Sheet {
        match self {
            Project::Real => &REAL,
            Project::Invented => &INVENTED,
        }
    }
}

/// A project as a type, since the browser makes a class of each desk.
pub trait Of {
    const PROJECT: Project;
}
pub struct Real;
impl Of for Real {
    const PROJECT: Project = Project::Real;
}
pub struct Invented;
impl Of for Invented {
    const PROJECT: Project = Project::Invented;
}

const RULES: Rules = Rules {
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

/// What he wrote. The real desk keeps both in the store of its page, and the trial on the device.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, FromJson)]
pub struct Written {
    /// The instants up to which he has seen everything, each from one press. The latest counts.
    pub looks: BTreeSet<At>,
    /// The answer to a question, by its name.
    pub answers: BTreeMap<String, String>,
}

impl Written {
    /// He has seen all that this page holds: its instant counts, and not the hour of the press.
    fn seen(&mut self, sheet: &Sheet) {
        self.looks.insert(sheet.built);
    }

    /// What is new was read after this instant.
    pub fn looked(&self, sheet: &Sheet) -> At {
        self.looks.last().copied().unwrap_or(sheet.looked)
    }
}

/// What a page is told.
#[derive(Debug, Clone, Serialize, FromJson)]
pub struct Told {
    pub project: Project,
    pub page: Page,
    pub written: Written,
    /// The pages that are open, which a list marks.
    pub open: Vec<String>,
}

/// What a page asks of the desk.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Asked {
    /// "I have seen these".
    Seen,
    /// "Show them as new again".
    NotSeen,
    Answer {
        question: String,
        words: String,
    },
    TakeBack {
        question: String,
    },
}

pub struct Desk<P> {
    stage: Stage<Page>,
    written: Written,
    of: PhantomData<P>,
}

#[derive(Serialize, Deserialize)]
struct Kept {
    desktop: Saved<Page>,
    written: Written,
}

impl<P: Of> tileshost::Desk for Desk<P> {
    type Page = Page;
    type Told = Told;
    type Act = Act;
    type Posted = Asked;

    fn open(kept: Option<&str>, _: &str) -> Self {
        let (desktop, written) = match kept.and_then(|kept| serde_json::from_str::<Kept>(kept).ok()) {
            Some(Kept { desktop, written }) => (Some(desktop), written),
            None => (None, Written::default()),
        };
        Desk { stage: Stage::restored(desktop, &Page::Today, RULES), written, of: PhantomData }
    }

    fn stage(&self) -> &Stage<Page> {
        &self.stage
    }

    fn stage_mut(&mut self) -> &mut Stage<Page> {
        &mut self.stage
    }

    fn name(&self, page: &Page) -> String {
        P::PROJECT.sheet().name(page).unwrap_or_else(|| "Not there".into())
    }

    fn told(&self, page: &Page) -> Told {
        Told {
            project: P::PROJECT,
            page: page.clone(),
            written: self.written.clone(),
            open: self.stage.drawing().open.into_iter().map(|name| name.page).collect(),
        }
    }

    fn does(&mut self, act: Act) -> Option<Step> {
        match act {}
    }

    fn posted(&mut self, asked: Asked) {
        match asked {
            Asked::Seen => self.written.seen(P::PROJECT.sheet()),
            Asked::NotSeen => {
                self.written.looks.pop_last();
            }
            Asked::Answer { question, words } => {
                self.written.answers.insert(question, words);
            }
            Asked::TakeBack { question } => {
                self.written.answers.remove(&question);
            }
        }
    }

    fn kept(&self) -> Option<String> {
        serde_json::to_string(&Kept { desktop: self.stage.saved(), written: self.written.clone() }).ok()
    }

    fn things(&self, list: &Page) -> Vec<Page> {
        let sheet = P::PROJECT.sheet();
        match list {
            Page::Micropapers => sheet.micropapers.iter().map(|f| Page::Micropaper(f.name.clone())).collect(),
            Page::Beliefs => sheet.beliefs.iter().map(|b| Page::Belief(b.name.clone())).collect(),
            Page::Goals => sheet.goals.iter().map(|g| Page::Goal(g.name.clone())).collect(),
            Page::Goal(goal) => sheet.experiments.iter().filter(|x| x.goal == *goal).map(|x| x.page()).collect(),
            Page::Today => sheet.questions.iter().map(|q| Page::Question(q.name.clone())).collect(),
            Page::Question(_) | Page::Micropaper(_) | Page::Belief(_) | Page::Experiment { .. } => Vec::new(),
        }
    }

    /// The front page, and each list that holds something.
    fn applications(&self) -> Vec<Application> {
        let today = Application { name: "Today".into(), href: Page::Today.href(), panel: Panel::None };
        let lists = [Page::Micropapers, Page::Beliefs, Page::Goals].into_iter().filter_map(|list| {
            let things = self.things(&list);
            let count = things.len();
            let few = things.iter().take(3).map(|p| Listed { name: self.name(p), href: p.href() }).collect();
            (count > 0).then(|| Application {
                name: self.name(&list),
                href: list.href(),
                panel: Panel::Things {
                    count: Count { shown: count.to_string(), said: format!("{count} in all") },
                    things: few,
                },
            })
        });
        std::iter::once(today).chain(lists).collect()
    }
}

/// Whether `page` is among those that are open.
pub fn open(told: &Told, page: &Page) -> bool {
    told.open.contains(&page.print())
}
