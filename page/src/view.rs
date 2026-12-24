//! Which of the library's numbers stand where. Every press is a link, but the one that copies a claim's name, and a list folds away what follows its first seven.

use components::{Back, Go, item};
use dialectic::Weighed;
use dialectic::belief::rivals;
use dialectic::context::{Context, Exhibit};
use dialectic::picture::Picture;
use dialectic::record::Kind;
use dialectic::words;
use prodrome_fpl::fpl::Instant;
use viewtree::gap::Mark;
use viewtree::kit::para;
use viewtree::{Node, view};

use crate::Msg;
use crate::chart::chart;
use crate::model::{Load, Model};
use crate::place::{Place, Sight};

/// How many rows a list shows before it folds.
const FEW: usize = 7;

/// The page the model's address names.
pub fn page(model: &Model) -> Node<Msg> {
    let only = |words| components::page("Dialectic", Back::Nowhere, words);
    let (place, read, left_out) = match (&model.place, &model.load) {
        (Err(words), _) | (_, Load::Failed(words) | Load::Held(_, _, Err(words))) => {
            return only(para("refused", words.as_str()));
        }
        (_, Load::Reading(_)) => return only(para("reading", "Reading the store")),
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
    components::page(title(&place.sight), back, view! { Div "body" [body, foot(place, read, left_out)] })
}

/// The goal's claims, what moved a belief last, and the tests to run next.
fn home(place: &Place, read: &Weighed) -> Vec<Node<Msg>> {
    let goal = read.by_usefulness.iter().filter(|name| read.tree.delivers.contains_key(*name));
    let goal = goal.map(|name| row(place, read, name)).collect();
    let last = read.latest.iter().map(|of| link(place, read, &of.claim, words::moves(of, read.tree.at))).collect();
    let tests = read.tests.iter().map(|of| link(place, read, &of.claim, words::test(of))).collect();
    let all = format!("Every claim ({})", read.claims.len());
    vec![
        list("The goal", goal),
        list("What moved a belief last", last),
        list("What to test next", tests),
        components::column([("all", components::button(all, Go::Link(place.to(Sight::Claims))))]),
    ]
}

/// Every claim, the most useful first: the one list that does not fold, so that a browser's search finds a claim by its words.
fn index(place: &Place, read: &Weighed) -> Vec<Node<Msg>> {
    let rows: Vec<Node<Msg>> = read.by_usefulness.iter().map(|name| row(place, read, name)).collect();
    vec![view! { Ul "pile" [rows] }]
}

/// One claim: how sure we are, how the belief came there, what the claim is for, its evidence and its open tests. Its
/// sentence is the page's title.
fn claim(place: &Place, read: &Weighed, name: &str) -> Vec<Node<Msg>> {
    let Some(context) = Context::of(read, name) else {
        return vec![para("refused", format!("This store holds no claim {name} at this instant."))];
    };
    let (tree, numbers, seen) = (&read.tree, context.numbers, read.tree.at);
    let head =
        vec![para("sure", words::sure(numbers.belief)), para("facts", words::standing(numbers, tree.goal.as_ref()))];
    let rows = |names: &[&str]| names.iter().map(|name| row(place, read, name)).collect::<Vec<_>>();
    let purpose = tree.goal.as_ref().map(|_| view! { Li [words::purpose(&context)] });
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
            item(title, facts).opens(Go::Link(place.to(sight))).draw(Mark::Quiet)
        };
        of.iter().map(piece).collect::<Vec<_>>()
    };
    let why = match &context.claim.kind {
        Kind::Leaf(leaf) => {
            let prior = item(words::prior(&leaf.prior), words::sentence(&leaf.prior.why)).draw(Mark::Quiet);
            let steps = [pieces(&context.moved, words::exhibit), vec![prior]].concat();
            let idle = pieces(&context.idle, words::exhibit);
            let idle = fold(format!("{} that moved nothing", idle.len()), idle);
            let others = rivals(leaf).iter().map(|r| view! { Li [words::sentence(r)] }).collect();
            vec![
                chart(&Picture::of(context.claim, leaf, &numbers.course, seen)),
                section("Why", steps, idle),
                list("What else could explain it", others),
            ]
        }
        Kind::Parent(parent) => {
            vec![list(words::rule(parent.rule), parent.parts.iter().map(|part| row(place, read, part)).collect())]
        }
    };
    let named = item(name, "Its name in a command").press("Copy", Msg::Copied(name.to_owned())).draw(Mark::Quiet);
    let tests = list("What to test next", pieces(&context.open, words::open));
    let up = rows(context.up.as_deref().unwrap_or_default());
    let goal = list("What it is for", purpose.into_iter().chain(up).collect());
    let around = vec![
        list("What bears on it", rows(&context.beneath)),
        list("What was said of it", said(context.remarks.iter().map(|r| words::remark(r, seen)))),
        view! { Ul "pile" [named] },
    ];
    [head, why, vec![tests, goal, list("It also bears on", aside.collect())], beside.collect(), around].concat()
}

/// One piece of evidence: what it did, the claim it bears on, and what the store says of it in the order it happened.
fn evidence(place: &Place, read: &Weighed, id: &str) -> Vec<Node<Msg>> {
    let Some(exhibit) = Exhibit::of(read, id) else {
        return vec![para("refused", format!("This store holds no evidence {id} at this instant."))];
    };
    vec![
        para("sure", words::did(&exhibit, read.tree.at)),
        list("What it bears on", vec![row(place, read, exhibit.claim)]),
        list("What was written", said(words::told(&exhibit, read.tree.at).into_iter())),
    ]
}

fn said(rows: impl Iterator<Item = (String, String)>) -> Vec<Node<Msg>> {
    rows.map(|(words, under)| item(words, under).draw(Mark::Quiet)).collect()
}

/// How the store was read, and what of it was not.
fn foot(place: &Place, read: &Weighed, left_out: usize) -> Node<Msg> {
    let without = match place.reader.without.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => String::new(),
        actors => format!(", not trusting {}", actors.join(", ")),
    };
    let missing = if left_out == 0 { String::new() } else { format!(". {left_out} objects could not be read") };
    para("foot", format!("{}{without}{missing}", words::as_of(read.tree.at)))
}

/// Rows under a heading, and nothing where there are none.
fn list(heading: &str, rows: Vec<Node<Msg>>) -> Node<Msg> {
    section(heading, rows, viewtree::node::slot(None))
}

/// The same, with something folded under it.
fn section(heading: &str, mut rows: Vec<Node<Msg>>, under: Node<Msg>) -> Node<Msg> {
    let rest = rows.split_off(rows.len().min(FEW));
    let more = fold(format!("{} more", rest.len()), rest);
    let body =
        (!rows.is_empty()).then(|| view! { Section [view! { H2 [heading] }, view! { Ul "pile" [rows] }, more, under] });
    viewtree::node::slot(body)
}

/// Rows behind their number, and nothing where there are none.
fn fold(number: String, rows: Vec<Node<Msg>>) -> Node<Msg> {
    let folded = view! { Details [view! { Summary [number] }, view! { Ul "pile" [rows.clone()] }] };
    viewtree::node::slot((!rows.is_empty()).then_some(folded))
}

/// A claim in a list, linked to its page.
fn row(place: &Place, read: &Weighed, name: &str) -> Node<Msg> {
    link(place, read, name, words::sure(read.claims[name].belief))
}

fn link(place: &Place, read: &Weighed, name: &str, facts: String) -> Node<Msg> {
    item(words::title(name, &read.tree.claims[name]), facts)
        .opens(Go::Link(place.to(Sight::Claim(name.to_owned()))))
        .draw(Mark::Quiet)
}
