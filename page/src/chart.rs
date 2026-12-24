//! The picture of a belief: a line that steps at each piece of evidence, over time, beside the seven words. Prosopon's
//! catalogue has no such part, and this file goes when it has one (docs/what-was-missing.md, "A line that steps").
//!
//! A view can write no style, so a length is a whole percent in `data-p`, which `web/index.html` reads as `--p`.

use dialectic::picture::{Picture, height, words};
use dialectic::scale::Likelihood;
use dialectic::words as said;
use viewtree::Attr::{AriaLabel, Class, Data, Role, Title};
use viewtree::{Node, view};

/// A share of the picture as the two digits of a percent.
fn percent(share: f64) -> String {
    format!("{:02.0}", (share * 100.0).min(99.0))
}

/// A share to the nearest percent.
fn whole(share: f64) -> f64 {
    (share * 100.0).round() / 100.0
}

/// The lengths between places along one side, in whole percents that add up to the last place.
fn lengths(places: impl Iterator<Item = f64>) -> Vec<String> {
    let ends = std::iter::once(0.0).chain(places.map(whole)).collect::<Vec<_>>();
    ends.windows(2).map(|pair| percent(pair[1] - pair[0])).collect()
}

pub fn chart<A: Clone + 'static>(picture: &Picture<'_>) -> Node<A> {
    let levels: Vec<f64> = picture.stretches.iter().map(|stretch| stretch.belief).collect();
    let (first, last) = (levels[0], levels[levels.len() - 1]);
    let tall = lengths(words().iter().map(|(_, _, end)| *end));
    let scale = words().into_iter().zip(tall).rev().map(|((word, ..), tall)| {
        let class = if word == Likelihood::of(last) { "word now" } else { "word" };
        view! { Div {Class => class, Data("p") => tall} [word.to_string()] }
    });
    let wide = lengths(picture.stretches.iter().map(|stretch| stretch.until));
    let before = std::iter::once(first).chain(levels.iter().copied());
    let line = picture.stretches.iter().zip(wide).zip(before).map(|((stretch, wide), before)| {
        // Rounded before they are subtracted, so that a rise ends on its level.
        let (from, to) = (whole(height(before)), whole(height(stretch.belief)));
        let name = stretch.step.map(|step| said::named(&step.evidence)).unwrap_or_default();
        let rise = view! { Div "rise" {Data("p") => percent((to - from).abs())} [] };
        view! { Div "stretch" {Data("p") => wide, Title => name} [
            view! { Div "from" {Data("p") => percent(from.min(to))} [rise] },
            view! { Div "level" {Data("p") => percent(to)} [] },
        ] }
    });
    let (scale, line): (Vec<Node<A>>, Vec<Node<A>>) = (scale.collect(), line.collect());
    view! { Div "chart" {Role => "img", AriaLabel => said::way(first, last, levels.len() - 1)} [
        view! { Div "scale" [scale] },
        view! { Div "line" [line] },
        view! { Div "ends" [
            view! { Span [format!("{}, {}", said::chance(first), said::day(picture.from, picture.to))] },
            view! { Span [format!("{}, {}", said::chance(last), said::day(picture.to, picture.to))] },
        ] },
    ] }
}
