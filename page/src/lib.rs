//! A dialectic store in a browser: what we believe, why, and what to test next (AGENTS.md, "Rules for the page").
//!
//! The host fetches the store's objects (`prosopon-store`), the library reads them (`dialectic`), and this crate says which
//! of its numbers stand where. The address is the whole state.
#![forbid(unsafe_code)]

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
type Wire = prosopon::Input<Never, Handle, Handle, Handle, Beside>;

/// An input is an answer or a move of the address: the page keeps nothing on the device.
fn heard(input: prosopon::Input<Never, Never, Ask, Never>) -> Option<Msg> {
    use prosopon::Input::{Answered, Changed, Context, Heard, Held, Kept, Lost, Moved, Opened};
    match input {
        Answered { ask, answer } => Some(Msg::Answered(ask, answer)),
        Moved { hash } => Some(Msg::Moved(hash)),
        Kept { .. } => None,
        Context(ask) | Held { ask, .. } | Changed { ask, .. } | Heard { ask, .. } | Opened { ask } | Lost { ask } => {
            match ask {}
        }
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
    fn input(input: Self::Input, ask: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        input.resolve(ask).and_then(|i| heard(i.bare()))
    }

    type Reply = Reply<Handle, Handle>;
    fn reply(reply: Self::Reply, text: Vec<u8>, ask: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        reply.resolve(ask).and_then(|r| heard(r.with(text)))
    }
}

#[cfg(target_arch = "wasm32")]
viewtree::export_element!(DialecticPage = Page);
