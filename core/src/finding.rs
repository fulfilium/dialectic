//! What a picture of a micropaper draws (docs/findings-and-results.md, "The second step"). One function, `draw`, turns a
//! picture into a `Drawing`, and the page and the command line only print that value.

use std::collections::{BTreeMap, BTreeSet};

use prodrome_fpl::fpl::Instant;

use crate::record::{
    Bar, Film, Finding, Kind, Measurement, Named, NonEmpty, Outcome, Picture, Run, Said, Source, Tree, View,
};

/// A picture as it is drawn from one reading.
#[derive(Clone, Debug)]
pub enum Drawing<'a> {
    /// Words, a number, words.
    Number {
        /// The words before the number.
        before: &'a str,
        /// The number that stands.
        number: Drawn<'a>,
        /// The words after it.
        after: &'a str,
    },
    /// Bars on one scale, from 0 to the greatest of the numbers.
    Bars(NonEmpty<DrawnBar<'a>>),
    /// The labelled numbers of bars that a correction has left in two quantities or units, or with one below 0, so that
    /// they have no scale in common.
    Apart(NonEmpty<(&'a Said, Drawn<'a>)>),
    /// A film that a run made.
    Film {
        /// The run.
        run: &'a str,
        /// The film.
        film: &'a Film,
    },
    /// The picture names a measurement or a film that this reading does not hold: one dated later, or by a writer whom
    /// the reader does not trust.
    Unread,
}

/// A measured number as a drawing shows it.
#[derive(Clone, Copy, Debug)]
pub struct Drawn<'a> {
    /// The run it was measured on.
    pub run: &'a str,
    /// The measurement that stands: the one the view names, or the correction that replaced it.
    pub measurement: &'a Measurement,
}

/// One bar.
#[derive(Clone, Copy, Debug)]
pub struct DrawnBar<'a> {
    /// What it is called.
    pub label: &'a Said,
    /// Its number.
    pub number: Drawn<'a>,
    /// Its length, as a share of the longest.
    pub share: f64,
}

/// The measurement that stands for `named` in `runs`: the one that is what was named, or that has replaced it.
pub fn standing<'a>(named: &'a Named, runs: &'a BTreeMap<String, Run>) -> Option<Drawn<'a>> {
    fn holds(measurement: &Measurement, named: &Named) -> bool {
        (measurement.of == named.of && measurement.written == named.written)
            || measurement.replaces.iter().any(|old| holds(old, named))
    }
    let measurement = runs.get(&named.run)?.measurements.iter().find(|m| holds(m, named))?;
    Some(Drawn { run: &named.run, measurement })
}

/// The drawing of `picture`, with the numbers of `runs`.
pub fn draw<'a>(picture: &'a Picture, runs: &'a BTreeMap<String, Run>) -> Drawing<'a> {
    match picture {
        Picture::Film { run, film } => match runs.get(run).filter(|run| run.films.contains(film)) {
            Some(_) => Drawing::Film { run, film },
            None => Drawing::Unread,
        },
        Picture::View(View::Number { before, of, after }) => match standing(of, runs) {
            Some(number) => Drawing::Number { before, number, after },
            None => Drawing::Unread,
        },
        Picture::View(View::Bars(bars)) => draw_bars(bars, runs).unwrap_or(Drawing::Unread),
    }
}

fn draw_bars<'a>(bars: &'a NonEmpty<Bar>, runs: &'a BTreeMap<String, Run>) -> Option<Drawing<'a>> {
    let numbers = bars.iter().map(|bar| Some((&bar.label, standing(&bar.of, runs)?))).collect::<Option<Vec<_>>>()?;
    let value = |number: &Drawn<'_>| number.measurement.of.value.get();
    let scale = |number: &Drawn<'_>| {
        (&number.measurement.of.quantity, &number.measurement.of.unit) == {
            let first = &numbers[0].1.measurement.of;
            (&first.quantity, &first.unit)
        }
    };
    if numbers.iter().any(|(_, number)| !scale(number) || value(number) < 0.0) {
        return NonEmpty::of(numbers).map(Drawing::Apart);
    }
    let most = numbers.iter().map(|(_, number)| value(number)).fold(0.0, f64::max);
    let bars = numbers.into_iter().map(|(label, number)| {
        let share = if most > 0.0 { value(&number) / most } else { 0.0 };
        DrawnBar { label, number, share }
    });
    NonEmpty::of(bars).map(Drawing::Bars)
}

/// The dates of the corrections of the numbers that `picture` names.
fn corrections<'a>(picture: &'a Picture, runs: &'a BTreeMap<String, Run>) -> impl Iterator<Item = Instant> + 'a {
    let named: Vec<&Named> = match picture {
        Picture::Film { .. } => Vec::new(),
        Picture::View(View::Number { of, .. }) => vec![of],
        Picture::View(View::Bars(bars)) => bars.iter().map(|bar| &bar.of).collect(),
    };
    named.into_iter().filter_map(|named| {
        let stands = standing(named, runs)?.measurement;
        (stands.of != named.of || stands.written != named.written).then_some(stands.written.at)
    })
}

/// The date of what has been learned since `finding` was written, if anything has: the latest of the evidence that has
/// come out on its claims and on their parts, and of the corrections of the numbers it names. An open or withdrawn test
/// is no evidence.
pub fn newer(finding: &Finding, tree: &Tree) -> Option<Instant> {
    let mut dates: Vec<Instant> = corrections(&finding.picture, &tree.runs).collect();
    let mut claims: Vec<&str> = finding.claims.iter().map(String::as_str).collect();
    let mut seen = BTreeSet::new();
    while let Some(name) = claims.pop() {
        if !seen.insert(name) {
            continue;
        }
        // The reading checks that a finding's claims, and the parts of each, are claims of the tree.
        match &tree.claims[name].kind {
            Kind::Leaf(leaf) => dates.extend(leaf.evidence.iter().filter_map(|e| match &e.source {
                Source::Prediction(p) if matches!(p.outcome, Outcome::Open | Outcome::Void) => None,
                Source::Prediction(_) | Source::Reading(_) | Source::Paper(..) => Some(e.at),
            })),
            Kind::Parent(parent) => claims.extend(parent.parts.iter().map(String::as_str)),
        }
    }
    dates.into_iter().max().filter(|at| *at > finding.written.at)
}

/// The date of the latest correction, since `written`, of a number that one of `pictures` shows.
pub fn corrected<'a>(
    pictures: impl IntoIterator<Item = &'a Picture>,
    written: Instant,
    tree: &'a Tree,
) -> Option<Instant> {
    let dates = pictures.into_iter().flat_map(|picture| corrections(picture, &tree.runs));
    dates.max().filter(|at| *at > written)
}
