//! The program of one page: it is told what the page says, and draws it. Every press is a link, but the ones that fold a
//! list, copy a claim's name, and say "I have seen these" or take that back. It names roles and no colour or size, so the program it stands
//! in gives it its look.

use std::collections::BTreeSet;
use std::time::Duration;

use components::{
    Back, Field, Fold, Go, Heard, Keyed, Places, Rows, Sentence, Shape, Share, Sign, Steps, Telling, Title, Typed,
    button, column, field, film, item, link, rows, section, sentence,
};
use prosopon::Never;
use viewtree::gap::Mark;
use viewtree::host::Hosted;
use viewtree::{Beside, Handle, Node, Program, Subs};

use crate::claims::Posted;
use crate::sheet::{Belief, Cut, FEW, Found, Level, Part, Row, Sheet, Sought, To, Value};

/// The program of one page of the application.
pub struct Shown;

/// What the page says, and what the person did on it, which goes with its window.
#[derive(Debug, Clone)]
pub struct Model {
    sheet: Sheet,
    /// The lists that the person unfolded, by their places and headings.
    unfolded: BTreeSet<String>,
    /// What stands in the search field.
    typed: String,
}

/// What happens.
#[derive(Debug, Clone)]
pub enum Msg {
    /// The page says something else.
    Told(Box<Sheet>),
    /// The person folds or unfolds this list.
    Folded(String),
    /// The search field holds these words.
    Typed(String),
    /// This text goes to the clipboard.
    Copied(String),
    /// This goes to the program that the page stands in.
    Posts(Posted),
    /// Nothing follows: a key that types nothing, or the answer to a post, whose news comes as `Told`.
    Nothing,
}

/// The one ask that is answered: the post.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Asks {
    /// It was taken.
    Posted,
}
viewtree::kinded!(Asks: Posted);

type Effect = prosopon::Effect<Asks, Posted, Never>;
type Slot = prosopon::Slot<Never, Asks, Never>;

impl Program for Shown {
    type Model = Model;
    type Msg = Msg;
    type Effect = Effect;
    /// What the page says when it opens.
    type Flags = Sheet;
    type Slot = Slot;
    type Sub = prosopon::Sub<Never>;

    fn init(sheet: Sheet) -> (Model, Vec<Effect>) {
        (Model { sheet, unfolded: BTreeSet::new(), typed: String::new() }, Vec::new())
    }

    fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Told(told) => model.sheet = *told,
            Msg::Folded(list) => {
                if !model.unfolded.remove(&list) {
                    model.unfolded.insert(list);
                }
            }
            Msg::Typed(typed) => model.typed = typed,
            Msg::Copied(text) => return vec![Effect::Copy { text }],
            Msg::Posts(body) => return vec![Effect::Post { ask: Asks::Posted, path: "/desk".to_owned(), body }],
            Msg::Nothing => {}
        }
        Vec::new()
    }

    fn subscriptions(_: &Model) -> Subs<Slot, Self::Sub> {
        Subs::new()
    }

    fn view(model: &Model) -> Node<Msg> {
        let Sheet { title, facts, parts } = &model.sheet;
        components::page(Title::new(title.clone()).facts(facts.clone()), Back::Nowhere, column(model.drawn("", parts)))
    }
}

/// The program's boundary: it is told what its page says, and asks for its post alone.
impl Hosted for Shown {
    type Told = prosopon::Effect<Handle, Posted, Never>;

    fn told(effect: Effect, ask: impl FnMut(Slot) -> Handle) -> Self::Told {
        prosopon::told(effect, ask)
    }

    type Input = prosopon::Input<Sheet, Handle, Handle, Handle, Beside>;
    fn input(input: Self::Input, slot: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        match input.resolve(slot)? {
            prosopon::Input::Context(sheet) => Some(Msg::Told(Box::new(sheet))),
            prosopon::Input::Answered { ask: Asks::Posted, .. } => Some(Msg::Nothing),
            // A window's program keeps nothing on the device and no place in the address: the desktop does.
            prosopon::Input::Moved { .. } | prosopon::Input::Kept { ask: Asks::Posted, .. } => None,
            prosopon::Input::Held { ask, .. }
            | prosopon::Input::Changed { ask, .. }
            | prosopon::Input::Heard { ask, .. }
            | prosopon::Input::Opened { ask }
            | prosopon::Input::Lost { ask } => match ask {},
        }
    }

    type Reply = prosopon::Reply<Handle, Handle>;
    fn reply(reply: Self::Reply, _: Vec<u8>, slot: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        reply.resolve(slot).map(|_| Msg::Nothing)
    }
}

impl Model {
    /// `parts`, which stand in the place `under`, each known by its own place there.
    fn drawn(&self, under: &str, parts: &[Part]) -> Vec<(String, Node<Msg>)> {
        parts.iter().enumerate().map(|(n, part)| (n.to_string(), self.part(&format!("{under}/{n}"), part))).collect()
    }

    fn part(&self, place: &str, part: &Part) -> Node<Msg> {
        match part {
            Part::Sentence { words } => sentence(Telling::Read, words.clone()),
            Part::Note { words } => sentence(Telling::Note, words.clone()),
            Part::Belief { belief } => line(belief),
            Part::Rows { heading, rows, cut } => {
                let list = format!("{place} {}", heading.as_deref().unwrap_or_default());
                let drawn = self.cut(list, pile(rows), *cut);
                match heading {
                    Some(heading) => section(heading.clone(), drawn),
                    None => drawn,
                }
            }
            Part::Search { label, lists } => self.search(label, lists),
            Part::Seen { store } => {
                button("I have seen these", Go::Act(Msg::Posts(Posted::Seen { store: store.clone() })))
            }
            Part::TakeBack { store } => {
                button("Show them as new again", Go::Act(Msg::Posts(Posted::TakenBack { store: store.clone() })))
            }
            Part::Named { name } => {
                let named = item(Title::new(name.clone()).facts(["Its name in a command"]));
                rows([("name", named.press("Copy", Msg::Copied(name.clone())).draw(Mark::Quiet))]).into()
            }
            Part::Chapter { heading, parts } => section(heading.clone(), column(self.drawn(place, parts))),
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

    fn cut(&self, list: String, rows: Rows<Msg>, cut: Cut) -> Node<Msg> {
        match cut {
            Cut::Nowhere => rows.into(),
            Cut::After { rows: few } => {
                let fold = Fold::of_open(self.unfolded.contains(&list));
                rows.first(usize::from(few), fold, Msg::Folded(list))
            }
        }
    }

    /// The field, and of each list the rows that hold all that is typed, or a sentence where no row does.
    fn search(&self, label: &str, lists: &[Found]) -> Node<Msg> {
        let typed = self.typed.trim().to_lowercase();
        let typed: Vec<&str> = typed.split_whitespace().collect();
        let holds = |sought: &&Sought| typed.iter().all(|word| sought.words.contains(word));
        let found = lists.iter().filter_map(|Found { heading, rows }| {
            let rows: Vec<&Row> = rows.iter().filter(holds).map(|sought| &sought.row).collect();
            // What was searched for is shown whole.
            let cut = if typed.is_empty() { Cut::After { rows: FEW } } else { Cut::Nowhere };
            let drawn = (!rows.is_empty()).then(|| self.cut(heading.clone(), pile(rows), cut))?;
            Some((heading.clone(), section(heading.clone(), drawn)))
        });
        let mut found: Vec<(String, Node<Msg>)> = found.collect();
        if found.is_empty() {
            found.push(("none".to_owned(), sentence(Telling::Read, "None has these words.")));
        }
        let typing = Field::new("search", label, Keyed::Search { most: None }, self.typed.as_str());
        let typing = field(&typing, |heard| match heard {
            Heard::Typed(Typed(words)) => Msg::Typed(words),
            Heard::Escape => Msg::Typed(String::new()),
            Heard::Enter => Msg::Nothing,
        });
        column(std::iter::once(("field".to_owned(), typing)).chain(found))
    }
}

fn row(Row { title, facts, value, to }: &Row) -> Node<Msg> {
    let row = item(Title::new(title.clone()).facts(facts.clone()));
    let row = match value {
        Some(Value { words, place, was, could }) => {
            let places = Places::from(Share::clamped(*place)).with(Sign::Before, was.map(Share::clamped));
            let places = could.iter().fold(places, |all, end| all.with(Sign::Against, Share::clamped(*end)));
            row.measured(words.clone(), places)
        }
        None => row,
    };
    let row = match to {
        To::Nowhere => row,
        To::Page { href } => row.opens(Go::Link(href.clone())),
        To::Open { href } => row.current(Go::Link(href.clone())),
    };
    row.draw(Mark::Quiet)
}

fn line(belief: &Belief) -> Node<Msg> {
    let level = |level: &Level| Steps::level(Share::clamped(level.height), Duration::from_millis(level.held_ms));
    let line = belief.then.iter().map(level).fold(level(&belief.first), Steps::then);
    let bands = belief.bands.iter().map(|band| (band.word.clone(), Share::clamped(band.begin)));
    let ends = [&belief.from, &belief.to].map(|end| (end.chance.clone(), end.day.clone()));
    components::steps(&line, bands, ends, belief.said.clone())
}

/// Rows, each known by where it stands.
fn pile<'a>(of: impl IntoIterator<Item = &'a Row>) -> Rows<Msg> {
    rows(of.into_iter().enumerate().map(|(n, of)| (n.to_string(), row(of))))
}
