//! Which of the library's numbers stand where. Every press is a link, and a list folds away what follows its first seven.

use components::{Back, Go, item};
use dialectic::Tree;
use dialectic::belief::{course, latest, rivals};
use dialectic::bounds::Interval;
use dialectic::grade::confidence;
use dialectic::record::{Kind, Leaf, Rule};
use dialectic::scale::Likelihood;
use dialectic::worth::{by_usefulness, open_tests, usefulness};
use prodrome_fpl::fpl::{Instant, iso};
use viewtree::gap::Mark;
use viewtree::kit::para;
use viewtree::{Node, view};

use crate::Msg;
use crate::model::{Load, Model, Shown};
use crate::place::{Place, Sight};

/// How many rows a list shows before it folds.
const FEW: usize = 7;

/// The page the model's address names.
pub fn page(model: &Model) -> Node<Msg> {
    let (place, shown, left_out) = match (&model.place, &model.load) {
        (Err(words), _) | (_, Load::Failed(words) | Load::Held(_, _, Err(words))) => {
            return para("refused", words.as_str());
        }
        (_, Load::Reading(_)) => return para("reading", "Reading the store"),
        (Ok(place), Load::Held(_, left_out, Ok(shown))) => (place, shown, *left_out),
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
        Sight::Home => home(place, shown),
        Sight::Claims => index(place, shown),
        Sight::Claim(name) => claim(place, shown, name),
    };
    components::page(title(&place.sight), back, view! { Div "body" [body, foot(place, &shown.tree, left_out)] })
}

/// The goal's claims, what moved a belief last, and the tests to run next.
fn home(place: &Place, shown: &Shown) -> Vec<Node<Msg>> {
    let tree = &shown.tree;
    let ordered = by_usefulness(tree);
    let goal = ordered.iter().filter(|(name, _)| tree.delivers.contains_key(*name));
    let goal = goal.map(|(name, _)| row(place, shown, name)).collect();
    let last = latest(tree)
        .iter()
        .map(|(name, m)| {
            let facts = format!("From {:.2} to {:.2} by {} on {}", m.from, m.to, m.evidence.id, day(m.evidence.at));
            link(place, name, words(name), facts)
        })
        .collect();
    let tests = open_tests(tree)
        .iter()
        .map(|t| {
            let facts =
                format!("{}, expected to move the belief by {:.2}, price {:.3}", t.evidence.id, t.movement, t.price);
            link(place, t.claim, words(t.claim), facts)
        })
        .collect();
    let all = format!("Every claim ({})", tree.claims.len());
    vec![
        list("The goal", goal),
        list("What moved a belief last", last),
        list("What to test next", tests),
        components::button(all, Go::Link(place.to(Sight::Claims))),
    ]
}

/// Every claim, the most useful first: the one list that does not fold, so that a browser's search finds a name.
fn index(place: &Place, shown: &Shown) -> Vec<Node<Msg>> {
    let rows: Vec<Node<Msg>> = by_usefulness(&shown.tree).iter().map(|(name, _)| row(place, shown, name)).collect();
    vec![view! { Ul "pile" [rows] }]
}

/// One claim: what it says, how sure we are, why, against what, and what it bears on.
fn claim(place: &Place, shown: &Shown, name: &str) -> Vec<Node<Msg>> {
    let tree = &shown.tree;
    let Some(claim) = tree.claims.get(name) else {
        return vec![para("refused", format!("This store holds no claim {name} at this instant."))];
    };
    let why = match &claim.kind {
        Kind::Leaf(leaf) => {
            vec![list("Why", reasons(leaf)), list("Against", rivals(leaf).iter().map(|r| view! { Li [*r] }).collect())]
        }
        Kind::Parent(parent) => {
            let rule = match parent.rule {
                Rule::All => "Holds when all of these hold",
                Rule::Any => "Holds when one of these holds",
            };
            vec![list(rule, parent.parts.iter().map(|part| row(place, shown, part)).collect())]
        }
    };
    let tests = open_tests(tree).into_iter().filter(|t| t.claim == name).map(|t| {
        let (h, r) = t.held_if;
        view! { Li [format!("{}: its line holds with {h:.2} if the claim does and {r:.2} if its rival does", t.evidence.id)] }
    });
    let bears = tree.serves.iter().filter(|s| s.child == name).map(|s| row(place, shown, &s.parent)).collect();
    let borne = by_usefulness(tree)
        .iter()
        .filter(|(child, _)| tree.serves.iter().any(|s| s.parent == name && s.child == *child))
        .map(|(child, _)| row(place, shown, child))
        .collect();
    let useful = format!("Confidence {}, usefulness {:.2}", confidence(tree, name), usefulness(tree, name));
    let head = vec![para("says", claim.says.as_str()), para("facts", sure(shown, name)), para("facts", useful)];
    [head, why, vec![list("To test", tests.collect()), list("It bears on", bears), list("What bears on it", borne)]]
        .concat()
}

/// The prior and each piece of evidence with what it did to the belief, the latest first.
fn reasons(leaf: &Leaf) -> Vec<Node<Msg>> {
    let mut rows: Vec<Node<Msg>> = course(leaf)
        .iter()
        .rev()
        .map(|m| {
            let e = m.evidence;
            let moved = if m.from == m.to { "Not moved".into() } else { format!("From {:.2} to {:.2}", m.from, m.to) };
            view! { Li [format!("{moved} by {} on {}, at a ratio of {}, in {}", e.id, day(e.at), m.ratio, e.cell)] }
        })
        .collect();
    rows.push(view! { Li [format!("Set at {:.2} by {}: {}", leaf.prior.p, leaf.prior.by, leaf.prior.why)] });
    rows
}

/// How the store was read, and what of it was not.
fn foot(place: &Place, tree: &Tree, left_out: usize) -> Node<Msg> {
    let without = match place.reader.without.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => String::new(),
        actors => format!(", not trusting {}", actors.join(", ")),
    };
    let missing = if left_out == 0 { String::new() } else { format!(". {left_out} objects could not be read") };
    para("foot", format!("Read at {}{without}{missing}", iso(tree.at)))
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
fn row(place: &Place, shown: &Shown, name: &str) -> Node<Msg> {
    link(place, name, words(name), sure(shown, name))
}

fn link(place: &Place, name: &str, title: String, facts: String) -> Node<Msg> {
    item(title, facts).opens(Go::Link(place.to(Sight::Claim(name.to_owned())))).draw(Mark::Quiet)
}

/// How sure we are of a claim, where it was tested and in the next cell.
fn sure(shown: &Shown, name: &str) -> String {
    let said = |i: Interval| i.point.map_or(format!("{:.2} to {:.2}", i.low, i.high), |p| format!("{p:.2}"));
    let belief = shown.beliefs[name];
    let word = belief.point.map_or(String::new(), |p| format!(", {}", Likelihood::of(p)));
    format!("{}{word}; {} in the next cell", said(belief), said(shown.next[name]))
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
