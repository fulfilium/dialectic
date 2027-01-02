//! The places of the desk: which page is opened from which, and the address of each.

use prodrome_json::{At, FromJson, Refused};
use serde::{Deserialize, Serialize, Serializer};
use tiles::{Address, Home, Px, Shape, Share};
use tileshost::{Dressed, Written};

/// A place. The four that nothing opens are the applications.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    Today,
    Question(String),
    Micropapers,
    Micropaper(String),
    Beliefs,
    Belief(String),
    Goals,
    Goal(String),
    /// An experiment, under the goal that it can move most.
    Experiment {
        goal: String,
        name: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Front,
    List,
    Thing,
    Experiment,
}

impl tiles::Page for Page {
    type Kind = Kind;

    fn kind(&self) -> Kind {
        match self {
            Page::Today => Kind::Front,
            Page::Micropapers | Page::Beliefs | Page::Goals => Kind::List,
            Page::Question(_) | Page::Micropaper(_) | Page::Belief(_) | Page::Goal(_) => Kind::Thing,
            Page::Experiment { .. } => Kind::Experiment,
        }
    }

    fn shape(&self) -> Shape {
        Shape::Flows { least: Px(if matches!(self.kind(), Kind::List) { 300 } else { 360 }) }
    }

    fn share(&self) -> Share {
        match self.kind() {
            Kind::List => Share::ONE,
            Kind::Front | Kind::Thing | Kind::Experiment => Share::TWO,
        }
    }
}

impl Home for Page {
    fn home(&self) -> Page {
        match self {
            Page::Today | Page::Question(_) => Page::Today,
            Page::Micropapers | Page::Micropaper(_) => Page::Micropapers,
            Page::Beliefs | Page::Belief(_) => Page::Beliefs,
            Page::Goals | Page::Goal(_) => Page::Goals,
            Page::Experiment { goal, .. } => Page::Goal(goal.clone()),
        }
    }
}

impl Address for Page {
    fn print(&self) -> String {
        match self {
            Page::Today => "/".into(),
            Page::Question(name) => format!("/question/{name}"),
            Page::Micropapers => "/micropapers".into(),
            Page::Micropaper(name) => format!("/micropapers/{name}"),
            Page::Beliefs => "/beliefs".into(),
            Page::Belief(name) => format!("/beliefs/{name}"),
            Page::Goals => "/goals".into(),
            Page::Goal(name) => format!("/goals/{name}"),
            Page::Experiment { goal, name } => format!("/goals/{goal}/{name}"),
        }
    }

    fn parse(s: &str) -> Option<Page> {
        let parts: Vec<&str> = s.strip_prefix('/')?.split('/').collect();
        match parts[..] {
            [""] => Some(Page::Today),
            ["micropapers"] => Some(Page::Micropapers),
            ["beliefs"] => Some(Page::Beliefs),
            ["goals"] => Some(Page::Goals),
            [_, ""] | [_, _, ""] => None,
            ["question", name] => Some(Page::Question(name.into())),
            ["micropapers", name] => Some(Page::Micropaper(name.into())),
            ["beliefs", name] => Some(Page::Belief(name.into())),
            ["goals", name] => Some(Page::Goal(name.into())),
            ["goals", goal, name] => Some(Page::Experiment { goal: goal.into(), name: name.into() }),
            [..] => None,
        }
    }
}

impl Dressed for Page {
    type Leaf = ();
    fn leaf(&self) {}
}

impl Page {
    /// What a link to it says.
    pub fn href(&self) -> String {
        format!("#{}", self.print())
    }
}

impl Serialize for Page {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(&self.print())
    }
}

impl FromJson for Page {
    fn read(at: At<'_>) -> Result<Page, Refused> {
        Written::read(at).map(|Written(page)| page)
    }
}
