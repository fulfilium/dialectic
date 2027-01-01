//! The line at the bottom of a desktop that has no Home: what `‹`, ↑, ↓, Take out and Fill do for the page in focus. It is
//! a program of the desktop and not of this application, and is here because Prosopon has none to take
//! (`docs/what-was-missing.md`).

use components::{Keyboard, Offers, Pressed};
use prosopon::Never;
use serde::Serialize;
use tileshost::{Press, Standing};
use viewtree::asks::Handle;
use viewtree::host::Hosted;
use viewtree::node::el;
use viewtree::{Node, Program, Tag};

/// The program of the line.
pub struct Bar;

#[derive(Debug, Clone)]
pub struct Model {
    standing: Standing,
    keys: Keyboard,
}

#[derive(Debug, Clone)]
pub enum Msg {
    /// Where the page in focus stands.
    Told(Box<Standing>),
    /// A button of the line was pressed.
    Press(Press),
    /// A key was pressed.
    Keys(Pressed<Msg>),
    /// The host has taken a press.
    Sent,
}

/// What the bar asks of the host: a press, which the host takes to its desktop.
#[derive(Debug, Clone, Serialize)]
pub struct Does {
    /// The press.
    pub press: Press,
}

/// The post of a press.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sent {
    /// The one ask.
    Sent,
}

viewtree::kinded!(Sent: Sent);

type Effect = prosopon::Effect<Sent, Does, Never>;
type Slot = prosopon::Slot<Never, Sent, Never>;

impl Program for Bar {
    type Model = Model;
    type Msg = Msg;
    type Effect = Effect;
    /// What it is told first, so it has its height before the windows are given their room.
    type Flags = Standing;
    type Slot = Slot;
    type Sub = viewtree::node::Never;

    fn init(standing: Standing) -> (Model, Vec<Effect>) {
        (Model { standing, keys: Keyboard::default() }, Vec::new())
    }

    fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Told(standing) => model.standing = *standing,
            Msg::Press(press) => {
                return vec![Effect::Post { ask: Sent::Sent, path: "/bar".into(), body: Does { press } }];
            }
            Msg::Keys(pressed) => {
                if let Some(msg) = model.keys.heard(pressed) {
                    return Self::update(model, msg);
                }
            }
            Msg::Sent => {}
        }
        Vec::new()
    }

    fn view(model: &Model) -> Node<Msg> {
        let offers = model.standing.offers(Offers::default(), Msg::Press);
        model.keys.with_sheet(offers, Msg::Keys, |keys| el(Tag::Div).child(model.standing.line(keys)))
    }
}

impl Hosted for Bar {
    type Told = prosopon::Effect<Handle, Does, Never>;

    fn told(effect: Effect, ask: impl FnMut(Slot) -> Handle) -> Self::Told {
        prosopon::told(effect, ask)
    }

    type Input = prosopon::Input<Standing, Handle, Handle, Handle, viewtree::Beside>;
    fn input(input: Self::Input, slot: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        match input.resolve(slot)? {
            prosopon::Input::Context(standing) => Some(Msg::Told(Box::new(standing))),
            prosopon::Input::Answered { ask: Sent::Sent, .. } => Some(Msg::Sent),
            prosopon::Input::Moved { .. } | prosopon::Input::Kept { ask: Sent::Sent, .. } => None,
            prosopon::Input::Held { ask, .. }
            | prosopon::Input::Changed { ask, .. }
            | prosopon::Input::Heard { ask, .. }
            | prosopon::Input::Opened { ask }
            | prosopon::Input::Lost { ask } => match ask {},
        }
    }

    type Reply = prosopon::Reply<Handle, Handle>;
    fn reply(reply: Self::Reply, _: Vec<u8>, slot: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        reply.resolve(slot).map(|_| Msg::Sent)
    }
}
