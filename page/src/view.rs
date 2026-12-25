//! Which of the library's numbers stand where. Every press is a link, but the one that copies a claim's name, and a list folds away what follows its first seven.

use std::time::Duration;

use components::{Back, Go, Share, Steps, Telling, Title, item, label, sentence};
use dialectic::Weighed;
use dialectic::belief::rivals;
use dialectic::context::{Context, Exhibit};
use dialectic::picture::{self, Picture};
use dialectic::record::Kind;
use dialectic::words;
use prodrome_fpl::fpl::Instant;
use viewtree::gap::Mark;
use viewtree::kit::disclosure;
use viewtree::{Node, view};

use crate::Msg;
use crate::model::{Load, Model};
use crate::place::{Place, Sight};

/// How many rows a list shows before it folds.
const FEW: usize = 7;

/// The page the model's address names.
pub fn page(model: &Model) -> Node<Msg> {
    let only = |words| components::page("Dialectic", Back::Nowhere, words);
    let (place, read, left_out) = match (&model.place, &model.load) {
        (Err(words), _) | (_, Load::Failed(words) | Load::Held(_, _, Err(words))) => {
            return only(sentence(Telling::Read, words.as_str()));
        }
        (_, Load::Reading(_)) => return only(sentence(Telling::Read, "Reading the store")),
        (Ok(place), Load::Held(_, left_out, Ok(read))) => (place, read, *left_out),
    };
    let title = |sight: &Sight| match sight {
        Sight::Home => "What we believe".to_owned(),
        Sight::Claims => "Every claim".to_owned(),
        Sight::Claim(name) => read.tree.claims.get(name).map_or(name.clone(), |claim| words::title(name, claim)),
        Sight::Evidence(id) => Exhibit::of(read, id).map_or(id.clone(), |exhibit| words::named(exhibit.evidence)),
    };
    let to = |words: &str, sight| Back::To(words.into(), Go::Link(place.to(sight)));
    let back = match &place.sight {
        Sight::Home => Back::Nowhere,
        Sight::Claims | Sight::Claim(_) => to("What we believe", Sight::Home),
        Sight::Evidence(id) => match Exhibit::of(read, id) {
            Some(exhibit) => to("The claim", Sight::Claim(exhibit.claim.to_owned())),
            None => to("What we believe", Sight::Home),
        },
    };
    let body = match &place.sight {
        Sight::Home => home(place, read),
        Sight::Claims => index(place, read),
        Sight::Claim(name) => claim(place, read, name),
        Sight::Evidence(id) => evidence(place, read, id),
    };
    // Keyed by the address, so that nothing of one place stays in the next: its line would move into the next one's.
    let parts = body.into_iter().flatten().chain([foot(place, read, left_out)]).enumerate();
    let parts = parts.map(|(n, part)| (format!("{n} {place}"), part));
    components::page(title(&place.sight), back, components::column(parts))
}

/// The parts of a page, one under another. One that has nothing to say is absent.
type Parts = Vec<Option<Node<Msg>>>;

/// The goal's claims, what moved a belief last, and the tests to run next.
fn home(place: &Place, read: &Weighed) -> Parts {
    let goal = read.by_usefulness.iter().filter(|name| read.tree.delivers.contains_key(*name));
    let goal = goal.map(|name| row(place, read, name)).collect();
    let last = read.latest.iter().map(|of| link(place, read, &of.claim, words::moves(of, read.tree.at))).collect();
    let tests = read.tests.iter().map(|of| link(place, read, &of.claim, words::test(of))).collect();
    let all = format!("Every claim ({})", read.claims.len());
    vec![
        list("The goal", goal),
        list("What moved a belief last", last),
        list("What to test next", tests),
        Some(components::button(all, Go::Link(place.to(Sight::Claims)))),
    ]
}

/// Every claim, the most useful first: the one list that does not fold, so that a browser's search finds a claim by its words.
fn index(place: &Place, read: &Weighed) -> Parts {
    vec![Some(pile(read.by_usefulness.iter().map(|name| row(place, read, name)).collect()))]
}

/// One claim: how sure we are, how the belief came there, what the claim is for, its evidence and its open tests. Its
/// sentence is the page's title.
fn claim(place: &Place, read: &Weighed, name: &str) -> Parts {
    let Some(context) = Context::of(read, name) else {
        return vec![Some(sentence(Telling::Read, format!("This store holds no claim {name} at this instant.")))];
    };
    let (tree, numbers, seen) = (&read.tree, context.numbers, read.tree.at);
    let sure = sentence(Telling::Read, words::sure(numbers.belief));
    let standing = sentence(Telling::Read, words::standing(numbers, tree.goal.as_ref()));
    let rows = |names: &[&str]| names.iter().map(|name| row(place, read, name)).collect::<Vec<_>>();
    let purpose = tree.goal.as_ref().map(|_| label(words::purpose(&context)));
    let aside = context.aside().map(|above| {
        let facts = format!("{}: {}", words::sure(read.claims[above.parent].belief), words::edge(above));
        link(place, read, above.parent, facts)
    });
    let beside = context.above.iter().map(|above| {
        let parent = words::title(above.parent, &tree.claims[above.parent]);
        list(&format!("What else bears on: {parent}"), rows(&above.siblings))
    });
    let pieces = |of: &[Exhibit], words: fn(&Exhibit, Instant) -> (String, String)| {
        let piece = |e: &Exhibit| {
            let ((title, facts), sight) = (words(e, seen), Sight::Evidence(e.evidence.id.clone()));
            item(Title::new(title).facts([facts])).opens(Go::Link(place.to(sight))).draw(Mark::Quiet)
        };
        of.iter().map(piece).collect::<Vec<_>>()
    };
    let why = match &context.claim.kind {
        Kind::Leaf(leaf) => {
            let began = Title::new(words::prior(&leaf.prior)).facts([words::sentence(&leaf.prior.why)]);
            let prior = item(began).draw(Mark::Quiet);
            let steps = [pieces(&context.moved, words::exhibit), vec![prior]].concat();
            let idle = pieces(&context.idle, words::exhibit);
            let idle = fold(format!("{} that moved nothing", idle.len()), idle);
            let others = rivals(leaf).iter().map(|r| label(words::sentence(r))).collect();
            vec![
                Some(line(&Picture::of(context.claim, leaf, &numbers.course, seen))),
                section("Why", steps, idle),
                list("What else could explain it", others),
            ]
        }
        Kind::Parent(parent) => {
            vec![list(words::rule(parent.rule), parent.parts.iter().map(|part| row(place, read, part)).collect())]
        }
    };
    let named = item(Title::new(name).facts(["Its name in a command"])).press("Copy", Msg::Copied(name.to_owned()));
    let tests = list("What to test next", pieces(&context.open, words::open));
    let up = rows(context.up.as_deref().unwrap_or_default());
    let goal = list("What it is for", purpose.into_iter().chain(up).collect());
    let around = vec![
        list("What bears on it", rows(&context.beneath)),
        list("What was said of it", said(context.remarks.iter().map(|r| words::remark(r, seen)))),
        Some(pile(vec![named.draw(Mark::Quiet)])),
    ];
    let head = Some(components::column([("sure", sure), ("standing", standing)]));
    [vec![head], why, vec![tests, goal, list("It also bears on", aside.collect())], beside.collect(), around].concat()
}

/// The belief over time, beside the seven words.
fn line(picture: &Picture) -> Node<Msg> {
    let height = |p| Share::clamped(picture::height(p));
    let level = |(belief, held): &(f64, Duration)| Steps::level(height(*belief), *held);
    let line = picture.steps.iter().map(level).fold(level(&picture.first), Steps::then);
    let bands = picture::words().map(|(word, begin)| (word.to_string(), Share::clamped(begin)));
    let (first, last) = (picture.first.0, picture.steps.last().unwrap_or(&picture.first).0);
    let end = |p, at| (words::chance(p), words::day(at, picture.to));
    let ends = [end(first, picture.from), end(last, picture.to)];
    components::steps(&line, bands, ends, words::drawn(first, last, picture.steps.len()))
}

/// One piece of evidence: what it did, the claim it bears on, and what the store says of it in the order it happened.
fn evidence(place: &Place, read: &Weighed, id: &str) -> Parts {
    let Some(exhibit) = Exhibit::of(read, id) else {
        return vec![Some(sentence(Telling::Read, format!("This store holds no evidence {id} at this instant.")))];
    };
    vec![
        Some(sentence(Telling::Read, words::did(&exhibit, read.tree.at))),
        list("What it bears on", vec![row(place, read, exhibit.claim)]),
        list("What was written", said(words::told(&exhibit, read.tree.at).into_iter())),
    ]
}

fn said(rows: impl Iterator<Item = (String, String)>) -> Vec<Node<Msg>> {
    rows.map(|(words, under)| item(Title::new(words).facts([under])).draw(Mark::Quiet)).collect()
}

/// How the store was read, and what of it was not.
fn foot(place: &Place, read: &Weighed, left_out: usize) -> Node<Msg> {
    let without = match place.reader.without.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => String::new(),
        actors => format!(", not trusting {}", actors.join(", ")),
    };
    let missing = if left_out == 0 { String::new() } else { format!(". {left_out} objects could not be read") };
    sentence(Telling::Note, format!("{}{without}{missing}", words::as_of(read.tree.at)))
}

/// Rows under a heading, and nothing where there are none.
fn list(heading: &str, rows: Vec<Node<Msg>>) -> Option<Node<Msg>> {
    section(heading, rows, None)
}

/// The same, with something folded under it.
fn section(heading: &str, mut rows: Vec<Node<Msg>>, under: Option<Node<Msg>>) -> Option<Node<Msg>> {
    let rest = rows.split_off(rows.len().min(FEW));
    let more = fold(format!("{} more", rest.len()), rest);
    (!rows.is_empty()).then(|| components::section(heading, view! { Div [pile(rows), more, under] }))
}

/// Rows behind their number, and nothing where there are none.
fn fold(number: String, rows: Vec<Node<Msg>>) -> Option<Node<Msg>> {
    (!rows.is_empty()).then(|| disclosure("", number, pile(rows)))
}

/// Rows, each known by where it stands: the page of one address holds the same ones until it is left.
fn pile(rows: Vec<Node<Msg>>) -> Node<Msg> {
    components::rows(rows.into_iter().enumerate().map(|(n, row)| (n.to_string(), row))).into()
}

/// A claim in a list, linked to its page.
fn row(place: &Place, read: &Weighed, name: &str) -> Node<Msg> {
    link(place, read, name, words::sure(read.claims[name].belief))
}

fn link(place: &Place, read: &Weighed, name: &str, facts: String) -> Node<Msg> {
    item(Title::new(words::title(name, &read.tree.claims[name])).facts([facts]))
        .opens(Go::Link(place.to(Sight::Claim(name.to_owned()))))
        .draw(Mark::Quiet)
}
