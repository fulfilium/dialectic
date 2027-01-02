//! The program of one page: it is told what the page says, and draws it. Every press is a link, but the one that copies a
//! claim's name. It names roles and no colour or size, so the program it stands in gives it its look.

use std::time::Duration;

use components::{Back, Go, Sentence, Shape, Share, Steps, Telling, Title, film, item, label, link, sentence};
use viewtree::gap::Mark;
use viewtree::host::Hosted;
use viewtree::kit::disclosure;
use viewtree::node::Never;
use viewtree::{Beside, Handle, Node, Program, view};

use crate::sheet::{Bar, Belief, Level, Part, Row, Sheet, To};

/// How many rows a list shows before it folds.
const FEW: usize = 7;

/// The program of one page of the application.
pub struct Shown;

/// What happens: the page says something else, or a claim's name is copied.
#[derive(Debug, Clone)]
pub enum Msg {
    /// The page says something else.
    Told(Box<Sheet>),
    /// This text goes to the clipboard.
    Copied(String),
}

/// The program asks for nothing, so these are never made.
type Asks = prosopon::Never;

impl Program for Shown {
    type Model = Sheet;
    type Msg = Msg;
    type Effect = prosopon::Effect<Asks, Asks, Asks>;
    /// What the page says when it opens.
    type Flags = Sheet;
    type Slot = Never;
    type Sub = Never;

    fn init(sheet: Sheet) -> (Sheet, Vec<Self::Effect>) {
        (sheet, Vec::new())
    }

    fn update(sheet: &mut Sheet, msg: Msg) -> Vec<Self::Effect> {
        match msg {
            Msg::Told(told) => *sheet = *told,
            Msg::Copied(text) => return vec![prosopon::Effect::Copy { text }],
        }
        Vec::new()
    }

    fn view(sheet: &Sheet) -> Node<Msg> {
        let parts = sheet.parts.iter().enumerate().map(|(n, part)| (n.to_string(), drawn(part)));
        components::page(sheet.title.clone(), Back::Nowhere, components::column(parts))
    }
}

/// The program's boundary: it is told what its page says, and asks for nothing.
pub type Told = prosopon::Input<Sheet, Asks, Asks, Asks, Beside>;

impl Hosted for Shown {
    type Told = prosopon::Effect<Handle, Asks, Asks>;

    fn told(effect: Self::Effect, _: impl FnMut(Never) -> Handle) -> Self::Told {
        prosopon::told(effect, |slot: prosopon::Slot<Asks, Asks, Asks>| match slot {
            prosopon::Slot::Held(ask) | prosopon::Slot::Asked(ask) | prosopon::Slot::Streamed(ask) => match ask {},
        })
    }

    type Input = Told;
    fn input(input: Told, _: impl FnOnce(Handle) -> Option<Never>) -> Option<Msg> {
        match input {
            prosopon::Input::Context(sheet) => Some(Msg::Told(Box::new(sheet))),
            // A window's program keeps no place in the address: the desktop does.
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
    fn reply(reply: Never, _: Vec<u8>, _: impl FnOnce(Handle) -> Option<Never>) -> Option<Msg> {
        match reply {}
    }
}

fn drawn(part: &Part) -> Node<Msg> {
    match part {
        Part::Sure { sure, standing } => components::column([
            ("sure", sentence(Telling::Read, sure.clone())),
            ("standing", sentence(Telling::Read, standing.clone())),
        ]),
        Part::Sentence { words } => sentence(Telling::Read, words.clone()),
        Part::Belief { belief } => line(belief),
        Part::Section { heading, rows, idle } => {
            let mut shown: Vec<Node<Msg>> = rows.iter().map(row).collect();
            let rest = shown.split_off(shown.len().min(FEW));
            let more = fold(format!("{} more", rest.len()), rest);
            let still: Vec<Node<Msg>> = idle.iter().map(row).collect();
            let still = fold(format!("{} that moved nothing", still.len()), still);
            components::section(heading.clone(), view! { Div [pile(shown), more, still] })
        }
        Part::Every { heading, rows } => components::section(heading.clone(), pile(rows.iter().map(row).collect())),
        Part::Named { name } => {
            let named = item(Title::new(name.clone()).facts(["Its name in a command"]));
            pile(vec![named.press("Copy", Msg::Copied(name.clone())).draw(Mark::Quiet)])
        }
        Part::Note { words } => sentence(Telling::Note, words.clone()),
        Part::Rows { rows } => {
            let mut shown: Vec<Node<Msg>> = rows.iter().map(row).collect();
            let rest = shown.split_off(shown.len().min(FEW));
            view! { Div [pile(shown), fold(format!("{} more", rest.len()), rest)] }
        }
        Part::Chapter { heading, parts } => {
            let parts = parts.iter().enumerate().map(|(n, part)| (n.to_string(), drawn(part)));
            components::section(heading.clone(), components::column(parts))
        }
        Part::Bars { caption, bars } => components::column([
            ("caption", sentence(Telling::Note, caption.clone())),
            ("bars", pile(bars.iter().map(bar).collect())),
        ]),
        Part::Quoted { before, number, href, after } => {
            let words = [before.clone().into(), link(number.clone(), href.clone()), after.clone().into()];
            sentence(Telling::Read, Sentence::from(words))
        }
        Part::Film { source, label, wide, high } => {
            let shape = Shape::of(*wide, *high).expect("a film's sides are above 0");
            film(source, label, shape)
        }
    }
}

fn bar(bar: &Bar) -> Node<Msg> {
    let facts = (!bar.facts.is_empty()).then(|| bar.facts.clone());
    let row = item(Title::new(bar.label.clone()).facts(facts)).measured(bar.value.clone(), Share::clamped(bar.share));
    press(row, &bar.to)
}

fn press(row: components::Item<Msg>, to: &To) -> Node<Msg> {
    let row = match to {
        To::Nowhere => row,
        To::Page { href } => row.opens(Go::Link(href.clone())),
        To::Open { href } => row.current(Go::Link(href.clone())),
    };
    row.draw(Mark::Quiet)
}

fn row(row: &Row) -> Node<Msg> {
    match row {
        Row::Said { words } => label(words.clone()),
        Row::Item { title, facts, to } => press(item(Title::new(title.clone()).facts([facts.clone()])), to),
    }
}

fn line(belief: &Belief) -> Node<Msg> {
    let level = |level: &Level| Steps::level(Share::clamped(level.height), Duration::from_millis(level.held_ms));
    let line = belief.then.iter().map(level).fold(level(&belief.first), Steps::then);
    let bands = belief.bands.iter().map(|band| (band.word.clone(), Share::clamped(band.begin)));
    let ends = [&belief.from, &belief.to].map(|end| (end.chance.clone(), end.day.clone()));
    components::steps(&line, bands, ends, belief.said.clone())
}

/// Rows behind their number, and nothing where there are none.
fn fold(number: String, rows: Vec<Node<Msg>>) -> Option<Node<Msg>> {
    (!rows.is_empty()).then(|| disclosure("", number, pile(rows)))
}

/// Rows, each known by where it stands: the page of one address holds the same ones until it is left.
fn pile(rows: Vec<Node<Msg>>) -> Node<Msg> {
    components::rows(rows.into_iter().enumerate().map(|(n, row)| (n.to_string(), row))).into()
}
