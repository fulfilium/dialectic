//! What a page says: which of the library's numbers stand where, as data. [`Claims::sheet`] makes one from the store and a
//! place, and [`crate::Shown`] draws it. Nothing here computes a number.

use std::time::Duration;

use dialectic::Weighed;
use dialectic::belief::rivals;
use dialectic::context::{Context, Exhibit};
use dialectic::finding::{Drawing, Drawn, draw};
use dialectic::picture::{self, Picture};
use dialectic::record::{Film, Finding, Kind, Run, Section, State, Telling};
use dialectic::weighed::{Dated, Since};
use dialectic::words;
use prodrome_fpl::fpl::Instant;
use prodrome_json::FromJson;
use serde::{Deserialize, Serialize};

use crate::claims::{Claims, Read};
use crate::place::{Page, Sight};

/// One page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
pub struct Sheet {
    /// The page's title.
    pub title: String,
    /// What it holds.
    pub parts: Vec<Part>,
}

/// One part of a page, drawn under the one before it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
#[serde(tag = "type")]
pub enum Part {
    /// How sure we are of a claim, and what stands beside that.
    Sure {
        /// The word and its number.
        sure: String,
        /// The confidence, the next cell and the worth.
        standing: String,
    },
    /// A sentence of the page.
    Sentence {
        /// In words.
        words: String,
    },
    /// The belief over time.
    Belief {
        /// Its line.
        belief: Belief,
    },
    /// Rows under a heading: the first seven, the others folded, and those that moved nothing folded after them.
    Section {
        /// The heading.
        heading: String,
        /// The rows.
        rows: Vec<Row>,
        /// The rows that moved nothing.
        idle: Vec<Row>,
    },
    /// Rows under a heading that never fold, so that a browser's search finds each by its words.
    Every {
        /// The heading.
        heading: String,
        /// The rows.
        rows: Vec<Row>,
    },
    /// The claim's name in a command, with a button that copies it.
    Named {
        /// The name.
        name: String,
    },
    /// How the store was read, and what of it was not.
    Note {
        /// In words.
        words: String,
    },
    /// The first seven rows under no heading, and the others folded.
    Rows {
        /// The rows.
        rows: Vec<Row>,
    },
    /// A section of a micropaper: its heading, and what stands under it.
    Chapter {
        /// The heading.
        heading: String,
        /// What stands under the heading.
        parts: Vec<Part>,
    },
    /// Bars on one scale, each a press away from its run.
    Bars {
        /// What they measure.
        caption: String,
        /// The bars.
        bars: Vec<Bar>,
    },
    /// A number in a sentence, the number a press away from its run.
    Quoted {
        /// The words before the number.
        before: String,
        /// The number with its unit.
        number: String,
        /// The link to its run.
        href: String,
        /// The words after it.
        after: String,
    },
    /// A film, which says what it would show where it is not there.
    Film {
        /// Where it is looked for, beside the page.
        source: String,
        /// What it shows and which file it is.
        label: String,
        /// How wide it is to how high.
        wide: u16,
        /// How high.
        high: u16,
    },
}

/// One bar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
pub struct Bar {
    /// What it is called.
    pub label: String,
    /// Its number with its unit.
    pub value: String,
    /// Its length, from 0 to 1.
    pub share: f64,
    /// What it was measured on, where the bars differ in it.
    pub facts: String,
    /// Where a press leads.
    pub to: To,
}

/// One row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
#[serde(tag = "type")]
pub enum Row {
    /// A thing with a line under it.
    Item {
        /// Its words.
        title: String,
        /// The line under them.
        facts: String,
        /// Where a press leads.
        to: To,
    },
    /// A sentence alone.
    Said {
        /// It.
        words: String,
    },
}

/// Where a press on a row leads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
#[serde(tag = "type")]
pub enum To {
    /// The row is words and takes no press.
    Nowhere,
    /// A page.
    Page {
        /// The link.
        href: String,
    },
    /// A page that is open in a window, which the row marks.
    Open {
        /// The link.
        href: String,
    },
}

/// The belief over time, beside the seven words.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
pub struct Belief {
    /// Where it began.
    pub first: Level,
    /// Each height it then stood at.
    pub then: Vec<Level>,
    /// The seven words.
    pub bands: Vec<Band>,
    /// Where the line begins.
    pub from: End,
    /// Where it ends.
    pub to: End,
    /// The picture in words.
    pub said: String,
}

/// A height, as a part of the picture's, and for how long the belief stood there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
pub struct Level {
    /// The height, from 0 to 1.
    pub height: f64,
    /// How long, in milliseconds.
    pub held_ms: u64,
}

/// A word of the scale, and where its band begins.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
pub struct Band {
    /// The word.
    pub word: String,
    /// From 0 to 1.
    pub begin: f64,
}

/// One end of the line: the belief there and its day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
pub struct End {
    /// The belief, as it is said.
    pub chance: String,
    /// The day.
    pub day: String,
}

impl Claims {
    /// What `page` says. `open` is every page that stands in a window, which its rows mark.
    pub fn sheet(&self, page: &Page, open: &[Page]) -> Sheet {
        let only = |words: String| Sheet { title: self.name(page), parts: vec![Part::Sentence { words }] };
        let (read, left_out) = match self.read(&page.reader) {
            Read::Coming => return only("Reading the store".to_owned()),
            Read::Failed(words) => return only(words),
            Read::Held(read, left_out) => (read, left_out),
        };
        let at = At { page, read: &read, open };
        let mut parts = match &page.sight {
            Sight::Claims => at.claims(),
            Sight::Claim(name) => at.claim(name),
            Sight::Evidence { claim, id } => at.evidence(claim, id),
            Sight::Micropaper(name) => at.micropaper(name),
            Sight::Run(name) => at.run(name),
        };
        parts.push(Part::Note { words: at.note(left_out) });
        Sheet { title: self.name(page), parts }
    }
}

/// A page of a store that is read.
struct At<'a> {
    page: &'a Page,
    read: &'a Weighed,
    open: &'a [Page],
}

impl At<'_> {
    /// The micropapers, the goal's claims, what moved a belief last, the tests to run next, every claim, the most useful
    /// first, and the runs that are going.
    fn claims(&self) -> Vec<Part> {
        let read = self.read;
        let micropapers: Vec<Row> = read.micropapers.iter().map(|dated| self.micropaper_row(dated)).collect();
        let micropapers = list("Micropapers", micropapers);
        let going = read.going.iter().map(|name| {
            let since = words::since(&read.tree.runs[name], read.tree.at);
            Row::Item { title: name.clone(), facts: since, to: self.to(Sight::Run(name.clone())) }
        });
        let going = list("Runs that are going", going.collect());
        let goal = read.by_usefulness.iter().filter(|name| read.tree.delivers.contains_key(*name));
        let goal = goal.map(|name| self.row(name)).collect();
        let last = read.latest.iter().map(|of| self.claim_row(&of.claim, words::moves(of, read.tree.at))).collect();
        let tests = read.tests.iter().map(|of| self.claim_row(&of.claim, words::test(of))).collect();
        let every: Vec<Row> = read.by_usefulness.iter().map(|name| self.row(name)).collect();
        let every =
            (!every.is_empty()).then(|| Part::Every { heading: format!("Every claim ({})", every.len()), rows: every });
        let claims = [list("The goal", goal), list("What moved a belief last", last), list("What to test next", tests)];
        std::iter::once(micropapers).chain(claims).chain([every, going]).flatten().collect()
    }

    fn micropaper_row(&self, dated: &Dated) -> Row {
        let micropaper = &self.read.tree.micropapers[&dated.name];
        let beliefs = micropaper.claims().into_iter().map(|claim| self.read.claims[claim].belief);
        let moved = (dated.moved(), micropaper.findings().count());
        let newer = dated.sections.iter().filter_map(|since| since.newer).max();
        Row::Item {
            title: words::sentence(micropaper.title.as_str()),
            facts: words::listed(beliefs, &micropaper.written, moved, newer, self.read.tree.at),
            to: self.to(Sight::Micropaper(dated.name.clone())),
        }
    }

    /// One micropaper: how many of its findings rest on a belief that has moved, the question, its sections in order and
    /// what it builds on. Its title is the page's.
    fn micropaper(&self, name: &str) -> Vec<Part> {
        let read = self.read;
        let seen = read.tree.at;
        let Some(dated) = read.micropapers.iter().find(|dated| dated.name == name) else {
            return vec![Part::Sentence { words: format!("This store holds no micropaper {name} at this instant.") }];
        };
        let micropaper = &read.tree.micropapers[name];
        let mut parts = Vec::new();
        if dated.moved() > 0 {
            let words = words::moved_findings(dated.moved(), micropaper.findings().count());
            parts.push(Part::Sentence { words });
        }
        parts.push(Part::Sentence { words: micropaper.asks.as_str().to_owned() });
        parts.extend(micropaper.sections().zip(&dated.sections).map(|(section, since)| match section {
            Section::Finding(finding) => self.finding(finding, since),
            Section::Telling(telling) => self.telling(telling, since),
        }));
        let builds_on = micropaper.builds_on.iter().map(|on| Row::Said { words: words::sentence(on.as_str()) });
        parts.extend(list("It builds on", builds_on.collect()));
        parts.push(Part::Note { words: words::micropaper(&micropaper.written, seen) });
        parts
    }

    /// A finding under its statement: what has been learned since it was written, its picture and the claims it rests on.
    fn finding(&self, finding: &Finding, since: &Since) -> Part {
        let read = self.read;
        let several = !finding.claims.rest.is_empty();
        let mut parts: Vec<Part> = since
            .shifted
            .iter()
            .map(|s| {
                let title = several.then(|| words::title(&s.claim, &read.tree.claims[&s.claim]));
                Part::Sentence { words: words::shifted(title.as_deref(), s.then, s.now) }
            })
            .collect();
        parts.extend(since.newer.map(|at| Part::Sentence { words: words::newer(at, read.tree.at) }));
        parts.extend(self.picture(&finding.picture));
        parts.push(Part::Note { words: "It rests on".to_owned() });
        parts.push(Part::Rows { rows: finding.claims.iter().map(|claim| self.row(claim)).collect() });
        Part::Chapter { heading: finding.says.as_str().to_owned(), parts }
    }

    fn telling(&self, telling: &Telling, since: &Since) -> Part {
        let mut parts = vec![Part::Sentence { words: telling.words.as_str().to_owned() }];
        parts.extend(since.newer.map(|at| Part::Sentence { words: words::newer(at, self.read.tree.at) }));
        parts.extend(telling.pictures.iter().flat_map(|picture| self.picture(picture)));
        Part::Chapter { heading: telling.heading.as_str().to_owned(), parts }
    }

    /// A picture of a micropaper, as `finding::draw` drew it. Under a film stands the way to the run that made it.
    fn picture(&self, picture: &dialectic::record::Picture) -> Vec<Part> {
        let read = self.read;
        match draw(picture, &read.tree.runs) {
            Drawing::Number { before, number, after } => vec![Part::Quoted {
                before: before.to_owned(),
                number: words::amount(&number.measurement.of),
                href: self.page.to(Sight::Run(number.run.to_owned())).href(),
                after: after.to_owned(),
            }],
            Drawing::Bars(bars) => {
                fn on<'a>(number: Drawn<'a>) -> &'a str {
                    number.measurement.of.on.as_str()
                }
                let differ = bars.iter().any(|bar| on(bar.number) != on(bars.first.number));
                let caption = words::caption(bars.iter().map(|bar| &bar.number.measurement.of));
                let bars = bars.iter().map(|bar| Bar {
                    label: bar.label.as_str().to_owned(),
                    value: words::amount(&bar.number.measurement.of),
                    share: bar.share,
                    facts: if differ { words::sentence(on(bar.number)) } else { String::new() },
                    to: self.to(Sight::Run(bar.number.run.to_owned())),
                });
                vec![Part::Bars { caption, bars: bars.collect() }]
            }
            Drawing::Apart(numbers) => {
                let rows = numbers.iter().map(|(label, number)| Row::Item {
                    title: format!("{}: {}", label.as_str(), words::amount(&number.measurement.of)),
                    facts: words::sentence(number.measurement.of.quantity.as_str()),
                    to: self.to(Sight::Run(number.run.to_owned())),
                });
                vec![Part::Note { words: words::APART.to_owned() }, Part::Rows { rows: rows.collect() }]
            }
            Drawing::Film { run, film } => {
                let made = Row::Item {
                    title: "The run that made it".to_owned(),
                    facts: words::state(&read.tree.runs[run], read.tree.at),
                    to: self.to(Sight::Run(run.to_owned())),
                };
                vec![filmed(film, run), Part::Rows { rows: vec![made] }]
            }
            Drawing::Unread => vec![Part::Note { words: words::UNREAD.to_owned() }],
        }
    }

    /// One run: whether it is going or how it ended, its command, what was measured on it, the films it made and what it
    /// tested.
    fn run(&self, name: &str) -> Vec<Part> {
        let read = self.read;
        let seen = read.tree.at;
        let Some(run): Option<&Run> = read.tree.runs.get(name) else {
            return vec![Part::Sentence { words: format!("This store holds no run {name} at this instant.") }];
        };
        let mut parts = vec![Part::Sentence { words: words::state(run, seen) }];
        parts.extend(match &run.state {
            State::Going => None,
            State::Ended { written, .. } => Some(Part::Note { words: words::written(written, seen) }),
        });
        let command = (run.command.clone(), words::launch(run, seen));
        parts.extend(list("What it ran", said(std::iter::once(command))));
        let measured = run.measurements.iter().map(|m| words::measurement(m, seen));
        parts.extend(list("Measured", said(measured)));
        let films: Vec<Part> = run.films.iter().map(|film| filmed(film, name)).collect();
        parts.extend((!films.is_empty()).then(|| Part::Chapter { heading: "It made".to_owned(), parts: films }));
        let tested = run.tests.iter().filter_map(|id| Exhibit::of(read, id)).map(|exhibit| {
            let sight = Sight::Evidence { claim: exhibit.claim.to_owned(), id: exhibit.evidence.id.clone() };
            let (title, _) = words::exhibit(&exhibit, seen);
            let claim = words::title(exhibit.claim, &read.tree.claims[exhibit.claim]);
            Row::Item { title, facts: claim, to: self.to(sight) }
        });
        parts.extend(list("What it tested", tested.collect()));
        parts
    }

    /// One claim: how sure we are, how the belief came there, what the claim is for, its evidence and its open tests. Its
    /// sentence is the page's title.
    fn claim(&self, name: &str) -> Vec<Part> {
        let read = self.read;
        let Some(context) = Context::of(read, name) else {
            return vec![Part::Sentence { words: format!("This store holds no claim {name} at this instant.") }];
        };
        let (tree, numbers, seen) = (&read.tree, context.numbers, read.tree.at);
        let head =
            Part::Sure { sure: words::sure(numbers.belief), standing: words::standing(numbers, tree.goal.as_ref()) };
        let rows = |names: &[&str]| names.iter().map(|name| self.row(name)).collect::<Vec<_>>();
        let purpose = tree.goal.as_ref().map(|_| Row::Said { words: words::purpose(&context).to_owned() });
        let aside = context.aside().map(|above| {
            let facts = format!("{}: {}", words::sure(read.claims[above.parent].belief), words::edge(above));
            self.claim_row(above.parent, facts)
        });
        let beside = context.above.iter().map(|above| {
            let parent = words::title(above.parent, &tree.claims[above.parent]);
            list(&format!("What else bears on: {parent}"), rows(&above.siblings))
        });
        let pieces = |of: &[Exhibit], words: fn(&Exhibit, Instant) -> (String, String)| {
            let piece = |e: &Exhibit| {
                let (title, facts) = words(e, seen);
                let sight = Sight::Evidence { claim: name.to_owned(), id: e.evidence.id.clone() };
                Row::Item { title, facts, to: self.to(sight) }
            };
            of.iter().map(piece).collect::<Vec<_>>()
        };
        let why = match &context.claim.kind {
            Kind::Leaf(leaf) => {
                let began = Row::Item {
                    title: words::prior(&leaf.prior),
                    facts: words::sentence(&leaf.prior.why),
                    to: To::Nowhere,
                };
                let steps = [pieces(&context.moved, words::exhibit), vec![began]].concat();
                let idle = pieces(&context.idle, words::exhibit);
                let others = rivals(leaf).iter().map(|r| Row::Said { words: words::sentence(r) }).collect();
                let picture = Picture::of(context.claim, leaf, &numbers.course, seen);
                vec![
                    Some(Part::Belief { belief: belief(&picture) }),
                    Some(Part::Section { heading: "Why".to_owned(), rows: steps, idle }),
                    list("What else could explain it", others),
                ]
            }
            Kind::Parent(parent) => {
                vec![list(words::rule(parent.rule), parent.parts.iter().map(|part| self.row(part)).collect())]
            }
        };
        let tests = list("What to test next", pieces(&context.open, |e, _| words::open(e)));
        let up = rows(context.up.as_deref().unwrap_or_default());
        let goal = list("What it is for", purpose.into_iter().chain(up).collect());
        let around = [
            list("What bears on it", rows(&context.beneath)),
            list("What was said of it", said(context.remarks.iter().map(|r| words::remark(r, seen)))),
            Some(Part::Named { name: name.to_owned() }),
        ];
        let after = [tests, goal, list("It also bears on", aside.into_iter().collect())];
        std::iter::once(Some(head)).chain(why).chain(after).chain(beside).chain(around).flatten().collect()
    }

    /// One piece of evidence: what it did, the claim it bears on, and what the store says of it in the order it happened.
    fn evidence(&self, claim: &str, id: &str) -> Vec<Part> {
        let read = self.read;
        let Some(exhibit) = Exhibit::of(read, id).filter(|exhibit| exhibit.claim == claim) else {
            return vec![Part::Sentence {
                words: format!("This store holds no evidence {id} on the claim {claim} at this instant."),
            }];
        };
        let did = Part::Sentence { words: words::did(&exhibit, read.tree.at) };
        let after = [
            list("What it bears on", vec![self.row(exhibit.claim)]),
            list(
                "What was written",
                words::told(&exhibit, read.tree.at).into_iter().map(|told| self.told(told)).collect(),
            ),
        ];
        std::iter::once(did).chain(after.into_iter().flatten()).collect()
    }

    /// How the store was read, and what of it was not.
    fn note(&self, left_out: usize) -> String {
        let without = match self.page.reader.without.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
            [] => String::new(),
            actors => format!(", not trusting {}", actors.join(", ")),
        };
        let missing = if left_out == 0 { String::new() } else { format!(". {left_out} objects could not be read") };
        format!("{}{without}{missing}", words::as_of(self.read.tree.at))
    }

    /// A line of a test's history. The launch of a run leads to the run.
    fn told(&self, told: words::Told<'_>) -> Row {
        let to = told.run.map_or(To::Nowhere, |run| self.to(Sight::Run(run.to_owned())));
        Row::Item { title: told.said, facts: told.under, to }
    }

    fn to(&self, sight: Sight) -> To {
        let to = self.page.to(sight);
        let href = to.href();
        if to != *self.page && self.open.contains(&to) { To::Open { href } } else { To::Page { href } }
    }

    /// A claim in a list, linked to its page.
    fn row(&self, name: &str) -> Row {
        self.claim_row(name, words::sure(self.read.claims[name].belief))
    }

    fn claim_row(&self, name: &str, facts: String) -> Row {
        let title = words::title(name, &self.read.tree.claims[name]);
        Row::Item { title, facts, to: self.to(Sight::Claim(name.to_owned())) }
    }
}

/// A film that the run `run` made, which stands beside the page.
fn filmed(film: &Film, run: &str) -> Part {
    Part::Film {
        source: format!("things/{}", film.sha256.to_hex()),
        label: words::film(film, run),
        wide: film.wide.get(),
        high: film.high.get(),
    }
}

/// Rows under a heading, and nothing where there are none.
fn list(heading: &str, rows: Vec<Row>) -> Option<Part> {
    (!rows.is_empty()).then(|| Part::Section { heading: heading.to_owned(), rows, idle: Vec::new() })
}

fn said(rows: impl Iterator<Item = (String, String)>) -> Vec<Row> {
    rows.map(|(title, facts)| Row::Item { title, facts, to: To::Nowhere }).collect()
}

fn belief(picture: &Picture) -> Belief {
    let level = |(belief, held): &(f64, Duration)| Level {
        height: picture::height(*belief),
        held_ms: u64::try_from(held.as_millis()).unwrap_or(u64::MAX),
    };
    let (first, last) = (picture.first.0, picture.steps.last().unwrap_or(&picture.first).0);
    let end = |p, at| End { chance: words::chance(p), day: words::day(at, picture.to) };
    Belief {
        first: level(&picture.first),
        then: picture.steps.iter().map(level).collect(),
        bands: picture::words().map(|(word, begin)| Band { word: word.to_string(), begin }).into(),
        from: end(first, picture.from),
        to: end(last, picture.to),
        said: words::drawn(first, last, picture.steps.len()),
    }
}
