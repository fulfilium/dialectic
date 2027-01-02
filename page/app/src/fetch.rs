//! The program that fetches one store for [`crate::Claims`]: the host fetches the store's objects (`prosopon-store`), and
//! this program posts what came to the path [`Fetch::PATH`]. It draws nothing.

use prodrome_json::FromJson;
use prosopon::Never;
use prosopon_store::address::{Address, Served, Stores};
use prosopon_store::fetch::Reading;
use prosopon_store::list::Outcome;
use prosopon_store::{Ask, bounds};
use serde::Serialize;
use viewtree::host::Hosted;
use viewtree::{Answer, Beside, Handle, Node, Program, Text, view};

use crate::claims::{Came, Fetched, Posted};

/// The program of one store's fetch.
pub struct Fetch;

/// What it is told when it starts.
#[derive(Debug, Clone, Serialize, FromJson)]
pub struct Wanted {
    /// The directory the page is served from, whose `store/` an address that names no store means.
    base: String,
    /// The store's address, or none for the one beside the page.
    store: Option<String>,
}

/// The flags of a [`Fetch`] for each of `stores`, as a JSON list, for a page served from the directory `base`.
#[must_use]
pub fn wanted(base: &str, stores: Vec<Option<String>>) -> String {
    let flags: Vec<Wanted> = stores.into_iter().map(|store| Wanted { base: base.to_owned(), store }).collect();
    serde_json::to_string(&flags).expect("strings are JSON")
}

/// A question this program asks the host.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Asks {
    /// One of the reading's.
    Reading(Ask),
    /// The post of what came.
    Posted,
}

viewtree::kinded!(Asks: Reading, Posted);

/// What happens: the host answers.
#[derive(Debug, Clone)]
pub struct Msg(Asks, Answer<Text>);

type Effect = prosopon::Effect<Asks, Posted, Never>;
type Slot = prosopon::Slot<Never, Asks>;

/// How far the store is read.
#[derive(Clone)]
pub enum Model {
    /// The store is being fetched.
    Reading(Option<String>, Box<Reading>),
    /// What came is posted.
    Done,
}

impl Fetch {
    /// Where what came is posted.
    pub const PATH: &str = "/claims/store";
}

impl Program for Fetch {
    type Model = Model;
    type Msg = Msg;
    type Effect = Effect;
    type Flags = Wanted;
    type Slot = Slot;
    type Sub = prosopon::Sub<Never, Never>;

    fn init(Wanted { base, store }: Wanted) -> (Model, Vec<Effect>) {
        let address = store.clone().unwrap_or_else(|| format!("{base}store/"));
        match Address::read(&address, &Served::of(&base)).and_then(|address| Stores::new(address, Vec::new())) {
            Err(refused) => (Model::Done, vec![posted(store, Came::Failed { words: refused.to_string() })]),
            Ok(stores) => {
                let (reading, asked) = Reading::begin(&stores);
                let mut asked: Vec<Effect> = asked.into_iter().map(passed).collect();
                asked.push(Effect::Timer { ask: Asks::Reading(Ask::Deadline), after: bounds::DEADLINE_MS });
                (Model::Reading(store, Box::new(reading)), asked)
            }
        }
    }

    fn update(model: &mut Model, Msg(ask, answer): Msg) -> Vec<Effect> {
        let (Model::Reading(store, reading), Asks::Reading(ask)) = (&mut *model, ask) else { return Vec::new() };
        let mut asked: Vec<Effect> = reading.answered(ask, answer).into_iter().map(passed).collect();
        let came = match reading.outcomes().as_deref() {
            Some([Outcome::Fetched(fetched)]) => Came::Objects {
                objects: fetched.held.iter().map(|object| (object.hash.clone(), object.text.clone())).collect(),
                missing: fetched.missing.len(),
            },
            Some([Outcome::Failed(words)]) => Came::Failed { words: words.clone() },
            _ => return asked,
        };
        asked.push(posted(store.take(), came));
        *model = Model::Done;
        asked
    }

    fn view(_: &Model) -> Node<Msg> {
        view! { Div }
    }
}

fn posted(store: Option<String>, came: Came) -> Effect {
    Effect::Post { ask: Asks::Posted, path: Fetch::PATH.to_owned(), body: Posted::Fetched(Fetched { store, came }) }
}

/// An effect of the reading as one of this program's. A reading asks for files and for the time, and nothing else.
fn passed(effect: prosopon_store::Effect) -> Effect {
    use prosopon::Effect::{
        Again, Announce, Back, Copy, Focus, Forget, Get, Go, Keep, Leave, Mark, Other, Post, Rendered, Replace, Scroll,
        Timer, Toast,
    };
    match effect {
        Get { ask, path } => Get { ask: Asks::Reading(ask), path },
        Timer { ask, after } => Timer { ask: Asks::Reading(ask), after },
        Other(never) => match never {},
        Again { .. }
        | Rendered { .. }
        | Post { .. }
        | Keep { .. }
        | Forget { .. }
        | Focus { .. }
        | Scroll { .. }
        | Copy { .. }
        | Go { .. }
        | Leave { .. }
        | Replace { .. }
        | Back { .. }
        | Toast { .. }
        | Announce { .. }
        | Mark { .. } => unreachable!("`Reading` asks with `Get` and `Timer` alone"),
    }
}

type Wire = prosopon::Input<Never, Handle, Handle, Handle, Beside>;

/// An input is an answer: this program keeps nothing on the device and hears no address.
fn heard(input: prosopon::Input<Never, Never, Asks, Never>) -> Option<Msg> {
    use prosopon::Input::{Answered, Changed, Context, Heard, Held, Kept, Lost, Moved, Opened};
    match input {
        Answered { ask, answer } => Some(Msg(ask, answer)),
        Moved { .. } | Kept { .. } => None,
        Context(ask) | Held { ask, .. } | Changed { ask, .. } | Heard { ask, .. } | Opened { ask } | Lost { ask } => {
            match ask {}
        }
    }
}

impl Hosted for Fetch {
    type Told = prosopon::Effect<Handle, Posted, Never>;

    fn told(effect: Effect, ask: impl FnMut(Slot) -> Handle) -> Self::Told {
        prosopon::told(effect, ask)
    }

    type Input = Wire;
    fn input(input: Self::Input, ask: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        input.resolve(ask).and_then(|i| heard(i.bare()))
    }

    type Reply = prosopon::Reply<Handle, Handle>;
    fn reply(reply: Self::Reply, text: Vec<u8>, ask: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        reply.resolve(ask).and_then(|r| heard(r.with(text)))
    }
}
