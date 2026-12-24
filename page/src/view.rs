//! Which of the library's numbers stand where. Every press is a link, and a list folds away what follows its first seven.

use components::{Back, Go, item};
use dialectic::Weighed;
use dialectic::belief::{Moved, rivals};
use dialectic::bounds::Interval;
use dialectic::record::{Kind, Leaf, Rule};
use dialectic::rows::Of;
use dialectic::scale::Likelihood;
use prodrome_fpl::fpl::{Instant, iso};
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
        Sight::Claim(name) => words(name),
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
    let last = read
        .latest
        .iter()
        .map(|of| {
            let last = &of.first.evidence;
            let facts = format!("From {:.2} to {:.2}, last by {} on {}", of.from(), of.to(), last.id, day(last.at));
            link(place, &of.claim, words(&of.claim), facts)
        })
        .collect();
    let tests = read
        .tests
        .iter()
        .map(|of| {
            let t = &of.first;
            let facts =
                format!("{}, expected to move the belief by {:.2}, price {:.3}", t.evidence.id, t.movement, t.price);
            link(place, &of.claim, words(&of.claim), facts)
        })
        .collect();
    let all = format!("Every claim ({})", read.claims.len());
    vec![
        list("The goal", goal),
        list("What moved a belief last", last),
        list("What to test next", tests),
        components::button(all, Go::Link(place.to(Sight::Claims))),
    ]
}

/// Every claim, the most useful first: the one list that does not fold, so that a browser's search finds a name.
fn index(place: &Place, read: &Weighed) -> Vec<Node<Msg>> {
    let rows: Vec<Node<Msg>> = read.by_usefulness.iter().map(|name| row(place, read, name)).collect();
    vec![view! { Ul "pile" [rows] }]
}

/// One claim: what it says, how sure we are, why, against what, and what it bears on.
fn claim(place: &Place, read: &Weighed, name: &str) -> Vec<Node<Msg>> {
    let tree = &read.tree;
    let Some(claim) = tree.claims.get(name) else {
        return vec![para("refused", format!("This store holds no claim {name} at this instant."))];
    };
    let numbers = &read.claims[name];
    let why = match &claim.kind {
        Kind::Leaf(leaf) => {
            vec![
                list("Why", reasons(leaf, &numbers.course)),
                list("Against", rivals(leaf).iter().map(|r| view! { Li [*r] }).collect()),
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
    let tests = read.tests.iter().filter(|of| of.claim == name).flat_map(Of::rows).map(|t| {
        let (h, r) = t.held_if;
        view! { Li [format!("{}: its line holds with {h:.2} if the claim does and {r:.2} if its rival does", t.evidence.id)] }
    });
    let bears = tree.serves.iter().filter(|s| s.child == name).map(|s| row(place, read, &s.parent)).collect();
    let borne = read
        .by_usefulness
        .iter()
        .filter(|child| tree.serves.iter().any(|s| s.parent == name && s.child == **child))
        .map(|child| row(place, read, child))
        .collect();
    let useful = format!("Confidence {}, usefulness {:.2}", numbers.confidence, numbers.usefulness);
    let head = vec![para("says", claim.says.as_str()), para("facts", sure(read, name)), para("facts", useful)];
    [head, why, vec![list("To test", tests.collect()), list("It bears on", bears), list("What bears on it", borne)]]
        .concat()
}

/// The prior and each piece of evidence with what it did to the belief, the latest first.
fn reasons(leaf: &Leaf, course: &[Moved]) -> Vec<Node<Msg>> {
    let mut rows: Vec<Node<Msg>> = course
        .iter()
        .rev()
        .map(|m| {
            let e = &m.evidence;
            let moved = if m.from == m.to { "Not moved".into() } else { format!("From {:.2} to {:.2}", m.from, m.to) };
            view! { Li [format!("{moved} by {} on {}, at a ratio of {}, in {}", e.id, day(e.at), m.ratio, e.cell)] }
        })
        .collect();
    rows.push(view! { Li [format!("Set at {:.2} by {}: {}", leaf.prior.p, leaf.prior.by, leaf.prior.why)] });
    rows
}

/// How the store was read, and what of it was not.
fn foot(place: &Place, read: &Weighed, left_out: usize) -> Node<Msg> {
    let without = match place.reader.without.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => String::new(),
        actors => format!(", not trusting {}", actors.join(", ")),
    };
    let missing = if left_out == 0 { String::new() } else { format!(". {left_out} objects could not be read") };
    para("foot", format!("Read at {}{without}{missing}", iso(read.tree.at)))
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
    link(place, name, words(name), sure(read, name))
}

fn link(place: &Place, name: &str, title: String, facts: String) -> Node<Msg> {
    item(title, facts).opens(Go::Link(place.to(Sight::Claim(name.to_owned())))).draw(Mark::Quiet)
}

/// How sure we are of a claim, where it was tested and in the next cell.
fn sure(read: &Weighed, name: &str) -> String {
    let said = |i: Interval| i.point.map_or(format!("{:.2} to {:.2}", i.low, i.high), |p| format!("{p:.2}"));
    let belief = read.claims[name].belief;
    let word = belief.point.map_or(String::new(), |p| format!(", {}", Likelihood::of(p)));
    format!("{}{word}; {} in the next cell", said(belief), said(read.claims[name].next))
}

/// A claim's name as words: a store names a claim by a short sentence with its spaces written as marks.
fn words(name: &str) -> String {
    let mut words = name.replace(['-', '_'], " ");
    if let Some(first) = words.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    words
}

fn day(at: Instant) -> String {
    iso(at).chars().take(10).collect()
}
