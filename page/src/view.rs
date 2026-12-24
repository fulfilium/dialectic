//! Which of the library's numbers stand where. Every press is a link, but the one that copies a claim's name, and a list folds away what follows its first seven.

use components::{Back, Go, item};
use dialectic::Weighed;
use dialectic::belief::{Moved, rivals};
use dialectic::record::{Kind, Leaf, Rule};
use dialectic::rows::Of;
use dialectic::words;
use viewtree::gap::Mark;
use viewtree::kit::para;
use viewtree::{Node, view};

use crate::Msg;
use crate::model::{Load, Model};
use crate::place::{Place, Sight};

/// How many rows a list shows before it folds.
const FEW: usize = 7;

/// The page the model's address names.
pub fn page(model: &Model) -> Node<Msg> {
    let (place, read, left_out) = match (&model.place, &model.load) {
        (Err(words), _) | (_, Load::Failed(words) | Load::Held(_, _, Err(words))) => {
            return para("refused", words.as_str());
        }
        (_, Load::Reading(_)) => return para("reading", "Reading the store"),
        (Ok(place), Load::Held(_, left_out, Ok(read))) => (place, read, *left_out),
    };
    let title = |sight: &Sight| match sight {
        Sight::Home => "What we believe".to_owned(),
        Sight::Claims => "Every claim".to_owned(),
        Sight::Claim(name) => read.tree.claims.get(name).map_or(name.clone(), |claim| words::title(name, claim)),
    };
    let back = match place.sight {
        Sight::Home => Back::Nowhere,
        Sight::Claims | Sight::Claim(_) => Back::To("What we believe".into(), Go::Link(place.to(Sight::Home))),
    };
    let body = match &place.sight {
        Sight::Home => home(place, read),
        Sight::Claims => index(place, read),
        Sight::Claim(name) => claim(place, read, name),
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
        components::button(all, Go::Link(place.to(Sight::Claims))),
    ]
}

/// Every claim, the most useful first: the one list that does not fold, so that a browser's search finds a claim by its words.
fn index(place: &Place, read: &Weighed) -> Vec<Node<Msg>> {
    let rows: Vec<Node<Msg>> = read.by_usefulness.iter().map(|name| row(place, read, name)).collect();
    vec![view! { Ul "pile" [rows] }]
}

/// One claim: how sure we are, why, against what, and what it bears on. Its sentence is the page's title.
fn claim(place: &Place, read: &Weighed, name: &str) -> Vec<Node<Msg>> {
    let tree = &read.tree;
    let Some(claim) = tree.claims.get(name) else {
        return vec![para("refused", format!("This store holds no claim {name} at this instant."))];
    };
    let numbers = &read.claims[name];
    let why = match &claim.kind {
        Kind::Leaf(leaf) => {
            vec![
                list("Why", reasons(read, leaf, &numbers.course)),
                list(
                    "What else could explain it",
                    rivals(leaf).iter().map(|r| view! { Li [words::sentence(r)] }).collect(),
                ),
            ]
        }
        Kind::Parent(parent) => {
            let rule = match parent.rule {
                Rule::All => "Holds when all of these hold",
                Rule::Any => "Holds when one of these holds",
            };
            vec![list(rule, parent.parts.iter().map(|part| row(place, read, part)).collect())]
        }
    };
    let tests = read.tests.iter().filter(|of| of.claim == name).flat_map(Of::rows).map(|test| {
        let which = format!("Run \"{}\", in {}", test.evidence.id, test.evidence.cell);
        item(which, words::line(test)).draw(Mark::Quiet)
    });
    let bears = tree.serves.iter().filter(|s| s.child == name).map(|s| row(place, read, &s.parent)).collect();
    let borne = read
        .by_usefulness
        .iter()
        .filter(|child| tree.serves.iter().any(|s| s.parent == name && s.child == **child))
        .map(|child| row(place, read, child))
        .collect();
    let head =
        vec![para("sure", words::sure(numbers.belief)), para("facts", words::standing(numbers, tree.goal.as_ref()))];
    let named = item(name, "Its name in a command").press("Copy", Msg::Copied(name.to_owned())).draw(Mark::Quiet);
    let around = vec![
        list("What to test next", tests.collect()),
        list("It bears on", bears),
        list("What bears on it", borne),
        view! { Ul "pile" [named] },
    ];
    [head, why, around].concat()
}

/// The prior and each piece of evidence with what it did to the belief, the latest first.
fn reasons(read: &Weighed, leaf: &Leaf, course: &[Moved]) -> Vec<Node<Msg>> {
    let steps = course.iter().rev().map(|step| {
        let which = format!("{}, in {}", step.evidence.id, step.evidence.cell);
        item(words::step(step, read.tree.at), which).draw(Mark::Quiet)
    });
    let prior = item(words::prior(&leaf.prior), words::sentence(&leaf.prior.why)).draw(Mark::Quiet);
    steps.chain([prior]).collect()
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
fn list(heading: &str, mut rows: Vec<Node<Msg>>) -> Node<Msg> {
    let rest = rows.split_off(rows.len().min(FEW));
    let more = format!("{} more", rest.len());
    viewtree::node::slot((!rows.is_empty()).then(|| {
        let folded =
            (!rest.is_empty()).then(|| view! { Details [view! { Summary [more] }, view! { Ul "pile" [rest] }] });
        view! { Section [view! { H2 [heading] }, view! { Ul "pile" [rows] }, viewtree::node::slot(folded)] }
    }))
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
