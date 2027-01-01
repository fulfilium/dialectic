//! The program of the notebook's page.

use components::{Back, Leads, Telling, column, mention, page, sentence};
use prodrome_json::FromJson;
use serde::Serialize;
use viewtree::host::Hosted;
use viewtree::node::Never;
use viewtree::{Beside, Handle, Node, Program};

/// A belief that the text names: the words of the link, its `href`, and what is behind it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, FromJson)]
pub struct Named {
    pub words: String,
    pub href: String,
    pub behind: String,
}

/// What the page is told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, FromJson)]
pub struct Around {
    pub text: Vec<String>,
    pub named: Named,
}

/// The program of the page.
pub struct Text;

type Asks = prosopon::Never;

impl Program for Text {
    type Model = Around;
    type Msg = Around;
    type Effect = prosopon::Effect<Asks, Asks, Asks>;
    type Flags = Around;
    type Slot = Never;
    type Sub = Never;

    fn init(around: Around) -> (Around, Vec<Self::Effect>) {
        (around, Vec::new())
    }

    fn update(around: &mut Around, told: Around) -> Vec<Self::Effect> {
        *around = told;
        Vec::new()
    }

    fn view(around: &Around) -> Node<Around> {
        let words =
            around.text.iter().enumerate().map(|(n, words)| (n.to_string(), sentence(Telling::Read, words.clone())));
        let Named { words: named, href, behind } = &around.named;
        let link = mention(named.clone(), Leads::To(href.clone()), behind.clone());
        page("Field notes", Back::Nowhere, column(words.chain([("named".to_owned(), link)])))
    }
}

impl Hosted for Text {
    type Told = prosopon::Effect<Handle, Asks, Asks>;

    fn told(effect: Self::Effect, _: impl FnMut(Never) -> Handle) -> Self::Told {
        prosopon::told(effect, |slot: prosopon::Slot<Asks, Asks, Asks>| match slot {
            prosopon::Slot::Held(ask) | prosopon::Slot::Asked(ask) | prosopon::Slot::Streamed(ask) => match ask {},
        })
    }

    type Input = prosopon::Input<Around, Asks, Asks, Asks, Beside>;
    fn input(input: Self::Input, _: impl FnOnce(Handle) -> Option<Never>) -> Option<Around> {
        match input {
            prosopon::Input::Context(around) => Some(around),
            prosopon::Input::Moved { .. } => None,
            prosopon::Input::Answered { ask, .. }
            | prosopon::Input::Kept { ask, .. }
            | prosopon::Input::Held { ask, .. }
            | prosopon::Input::Changed { ask, .. }
            | prosopon::Input::Heard { ask, .. }
            | prosopon::Input::Opened { ask }
            | prosopon::Input::Lost { ask } => match ask {},
        }
    }

    type Reply = Never;
    fn reply(reply: Never, _: Vec<u8>, _: impl FnOnce(Handle) -> Option<Never>) -> Option<Around> {
        match reply {}
    }
}
