//! The picture of a belief: a line that steps at each piece of evidence, over time, beside the seven words. Prosopon's
//! catalogue has no such part, and this file goes when it has one (docs/what-was-missing.md, "A line that steps").

use dialectic::picture::{Picture, height, words};
use dialectic::scale::Likelihood;
use dialectic::words as said;
use viewtree::Attr::{AriaLabel, Class, Data, Role, Title};
use viewtree::{Node, view};

/// A share of the picture's width or height, from 0 to 1, which the stylesheet reads as `--p`.
const SHARE: viewtree::Attr = Data("prop-p");

pub fn chart<A: Clone + 'static>(picture: &Picture<'_>) -> Node<A> {
    let levels: Vec<f64> = picture.stretches.iter().map(|stretch| stretch.belief).collect();
    let (first, last) = (levels[0], levels[levels.len() - 1]);
    let scale = words().into_iter().rev().map(|(word, from, to)| {
        let class = if word == Likelihood::of(last) { "word now" } else { "word" };
        view! { Div {Class => class, SHARE => (to - from).to_string()} [word.to_string()] }
    });
    let since = std::iter::once(0.0).chain(picture.stretches.iter().map(|stretch| stretch.until));
    let before = std::iter::once(first).chain(levels.iter().copied());
    let line = picture.stretches.iter().zip(since).zip(before).map(|((stretch, since), before)| {
        let (from, to) = (height(before), height(stretch.belief));
        let name = stretch.step.map(|step| said::named(&step.evidence)).unwrap_or_default();
        let rise = view! { Div "rise" {SHARE => (to - from).abs().to_string()} [] };
        view! { Div "stretch" {SHARE => (stretch.until - since).to_string(), Title => name} [
            view! { Div "from" {SHARE => from.min(to).to_string()} [rise] },
            view! { Div "level" {SHARE => to.to_string()} [] },
        ] }
    });
    let end = |p: f64, at| {
        view! { Div [view! { Div [said::chance(p)] }, view! { Div [said::day(at, picture.to)] }] }
    };
    let (scale, line): (Vec<Node<A>>, Vec<Node<A>>) = (scale.collect(), line.collect());
    view! { Div "chart" {Role => "img", AriaLabel => said::drawn(first, last, levels.len() - 1)} [
        view! { Div "scale" [scale] },
        view! { Div "course" [line] },
        view! { Div "ends" [
            end(first, picture.from), end(last, picture.to),
        ] },
    ] }
}
