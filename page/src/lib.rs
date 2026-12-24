//! A dialectic store in a browser: what we believe, why, and what to test next (AGENTS.md, "Rules for the page").
//!
//! The host fetches the store's objects (`prosopon-store`), the library reads them (`dialectic`), and this crate says which
//! of its numbers stand where. The address is the whole state.
#![forbid(unsafe_code)]

mod chart;
mod model;
mod place;
mod view;

use prodrome_json::FromJson;
use prosopon::{Never, Reply};
use prosopon_store::list::Row;
use prosopon_store::{Ask, Effect};
use viewtree::host::Hosted;
use viewtree::{Answer, Beside, Handle, Node, Program, Text};

pub use model::Model;
pub use place::{Place, Reader, Sight};

/// What the page is told when it opens: the directory it is served from, and its fragment.
#[derive(Debug, Clone, FromJson)]
pub struct Opening {
    base: String,
    hash: String,
}

/// What the page is told when its address moves.
#[derive(Debug, Clone, FromJson)]
pub struct Location {
    hash: String,
}

/// What happens: an answer comes, the address moves, or a claim's name is copied. Every other press is a link.
#[derive(Debug, Clone)]
pub enum Msg {
    /// The host's answer to an ask of the store's reading.
    Answered(Ask, Answer<Text>),
    /// The fragment the address holds now.
    Moved(String),
    /// This text goes to the clipboard.
    Copied(String),
}

type Slot = prosopon::Slot<Never, Ask>;
type Wire = prosopon::Input<Location, Handle, Handle, Handle, Beside>;

fn heard(input: prosopon::Input<Location, Never, Ask, Never>) -> Msg {
    use prosopon::Input::{Answered, Context, Heard, Held, Lost, Opened};
    match input {
        Answered { ask, answer } => Msg::Answered(ask, answer),
        Context(Location { hash }) => Msg::Moved(hash),
        Held { ask, .. } | Heard { ask, .. } | Opened { ask } | Lost { ask } => match ask {},
    }
}

/// The page as a program.
pub struct Page;

impl Program for Page {
    type Model = Model;
    type Msg = Msg;
    type Effect = Effect;
    type Flags = Opening;
    type Slot = Slot;
    type Sub = prosopon::Sub<Never, Never>;

    fn init(opening: Opening) -> (Model, Vec<Effect>) {
        Model::open(&opening.base, &opening.hash)
    }

    fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
        model.update(msg)
    }

    fn view(model: &Model) -> Node<Msg> {
        view::page(model)
    }
}

impl Hosted for Page {
    type Told = prosopon::Effect<Handle, Vec<Row>, Never>;
    fn told(effect: Effect, ask: impl FnMut(Slot) -> Handle) -> Self::Told {
        prosopon::told(effect, ask)
    }

    type Input = Wire;
    fn input(input: Wire, ask: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        input.resolve(ask).map(|i| heard(i.bare()))
    }

    type Reply = Reply<Handle, Handle>;
    fn reply(reply: Self::Reply, text: Vec<u8>, ask: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        reply.resolve(ask).map(|r| heard(r.with(text)))
    }
}

#[cfg(target_arch = "wasm32")]
viewtree::export_element!(DialecticPage = Page);
