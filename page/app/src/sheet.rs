//! What a page says: which of the library's numbers stand where, as data. [`Claims::sheet`] makes one from the store, what
//! the person has seen and a place, and [`crate::Shown`] draws it. Nothing here computes a number.

use std::time::Duration;

use dialectic::Weighed;
use dialectic::belief::rivals;
use dialectic::context::{Above, Context, Exhibit, Stands};
use dialectic::finding::{Drawing, Drawn, draw};
use dialectic::news::Change;
use dialectic::picture::{self, Picture};
use dialectic::record::{Film, Finding, Kind, Micropaper, Run, Section, State, Telling};
use dialectic::weighed::{Dated, Shifted, Since};
use dialectic::words;
use dialectic::worth::OpenTest;
use prodrome_fpl::fpl::Instant;
use prodrome_json::FromJson;
use serde::{Deserialize, Serialize};

use crate::claims::{Claims, Read};
use crate::place::{Page, Sight};

/// How many rows a list shows before it folds.
pub(crate) const FEW: u16 = 7;
/// How many rows a list shows that stands among others on a page.
const AMONG: u16 = 3;

/// One page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
pub struct Sheet {
    /// The page's title.
    pub title: String,
    /// What stands under the title.
    pub facts: Vec<String>,
    /// What it holds.
    pub parts: Vec<Part>,
}

/// One part of a page, drawn under the one before it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
#[serde(tag = "type")]
pub enum Part {
    /// A sentence of the page.
    Sentence {
        /// In words.
        words: String,
    },
    /// A sentence in the small type.
    Note {
        /// In words.
        words: String,
    },
    /// The belief over time.
    Belief {
        /// Its line.
        belief: Belief,
    },
    /// Rows, under a heading if they have one.
    Rows {
        /// The heading.
        heading: Option<String>,
        /// The rows, of which there is at least one.
        rows: Vec<Row>,
        /// Where the list folds.
        cut: Cut,
    },
    /// A field to search with, and the lists that it searches.
    Search {
        /// What the field says while it is empty.
        label: String,
        /// The lists.
        lists: Vec<Found>,
    },
    /// "I have seen these".
    Seen {
        /// The store whose records the person has then seen.
        store: Option<String>,
    },
    /// "Show them as new again", which takes the last press back.
    TakeBack {
        /// The store.
        store: Option<String>,
    },
    /// The claim's name in a command, with a button that copies it.
    Named {
        /// The name.
        name: String,
    },
    /// A section of a micropaper: its heading, and what stands under it.
    Chapter {
        /// The heading.
        heading: String,
        /// What stands under the heading.
        parts: Vec<Part>,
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

/// Where a list folds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, FromJson)]
#[serde(tag = "type")]
pub enum Cut {
    /// After so many rows.
    After {
        /// How many.
        rows: u16,
    },
    /// Nowhere, so that the browser's own search finds each row by its words.
    Nowhere,
}

/// A list that a field searches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
pub struct Found {
    /// Its heading.
    pub heading: String,
    /// Its rows.
    pub rows: Vec<Sought>,
}

/// A row that is found by words that it does not show.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
pub struct Sought {
    /// All the words it is found by, in small letters.
    pub words: String,
    /// The row.
    pub row: Row,
}

/// One row: a thing, what stands under it, and its number on a scale if it has one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
pub struct Row {
    /// Its words.
    pub title: String,
    /// The line under them.
    pub facts: Vec<String>,
    /// Its number.
    pub value: Option<Value>,
    /// Where a press leads.
    pub to: To,
}

/// A number with its place on a scale from 0 to 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromJson)]
pub struct Value {
    /// The number in words.
    pub words: String,
    /// The place.
    pub place: f64,
    /// Where it stood before.
    pub was: Option<f64>,
    /// Where else it could stand.
    pub could: Vec<f64>,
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
        let only =
            |words: String| Sheet { title: self.title(page), facts: Vec::new(), parts: vec![Part::Sentence { words }] };
        let (read, left_out) = match self.read(&page.reader) {
            Read::Coming => return only("Reading the store".to_owned()),
            Read::Failed(words) => return only(words),
            Read::Held(read, left_out) => (read, left_out),
        };
        let at = At { page, read: &read, open };
        let (facts, parts) = match &page.sight {
            Sight::Today => match self.today(&at, left_out) {
                Ok(today) => return today,
                Err(words) => return only(words),
            },
            Sight::Micropapers => match self.news(&page.reader, &read) {
                Ok((_, news)) => (Vec::new(), at.micropapers(&news.micropapers)),
                Err(words) => return only(words),
            },
            Sight::Beliefs => match self.news(&page.reader, &read) {
                Ok((looked, news)) => (Vec::new(), at.beliefs(looked, &news.moved)),
                Err(words) => return only(words),
            },
            Sight::Belief(name) => (Vec::new(), at.belief(name)),
            Sight::Evidence { claim, id } => (Vec::new(), at.evidence(claim, id)),
            Sight::Micropaper(name) => at.micropaper(name),
            Sight::Run(name) => (Vec::new(), at.run(name)),
        };
        Sheet { title: self.title(page), facts, parts }
    }

    /// The first page: the newest micropaper with its picture, the others that are new, the beliefs that moved most, and
    /// what runs. Where no micropaper is new, the latest ones stand there. A reading of a past instant takes no press,
    /// because it does not show all that the store holds.
    fn today(&self, at: &At<'_>, left_out: usize) -> Result<Sheet, String> {
        let read = at.read;
        let (looked, news) = self.news(&at.page.reader, read)?;
        let seen = |at: Instant| words::day(at, read.tree.at);
        let (title, facts) = match looked {
            _ if news.is_empty() => ("Nothing new", looked.map(|at| format!("You have seen all up to {}", seen(at)))),
            _ => ("New to you", looked.map(|at| format!("Since {}", seen(at)))),
        };
        let reader = &at.page.reader;
        let store = reader.at.is_none().then(|| reader.store.clone());
        let mut parts = Vec::new();
        if news.is_empty() && looked.is_some() {
            parts.extend(store.clone().map(|store| Part::TakeBack { store }));
        }
        let new: Vec<&Dated> = read.micropapers.iter().filter(|dated| news.micropapers.contains(&dated.name)).collect();
        if let Some((first, others)) = new.split_first() {
            parts.push(Part::Rows { heading: None, rows: vec![at.micropaper_row(first)], cut: Cut::Nowhere });
            let finding = &read.tree.micropapers[&first.name].findings.first.finding;
            parts
                .push(Part::Chapter { heading: finding.says.as_str().to_owned(), parts: at.picture(&finding.picture) });
            parts.extend(list("Also new", FEW, others.iter().map(|dated| at.micropaper_row(dated)).collect()));
        }
        parts.extend(list("What moved", AMONG, news.moved.iter().map(|change| at.moved(change)).collect()));
        if !news.is_empty() {
            parts.extend(store.map(|store| Part::Seen { store }));
        }
        if new.is_empty() {
            let latest = read.micropapers.iter().take(usize::from(AMONG)).map(|dated| at.micropaper_row(dated));
            parts.extend(list("The latest", AMONG, latest.collect()));
        }
        parts.extend(list("Running now", FEW, read.going.iter().map(|name| at.going(name)).collect()));
        parts.push(Part::Note { words: at.note(left_out) });
        Ok(Sheet { title: title.to_owned(), facts: facts.into_iter().collect(), parts })
    }
}

/// A page of a store that is read.
struct At<'a> {
    page: &'a Page,
    read: &'a Weighed,
    open: &'a [Page],
}

impl At<'_> {
    fn micropapers(&self, new: &[String]) -> Vec<Part> {
        let read = self.read;
        let sought = |dated: &Dated| Sought {
            words: words_of(&read.tree.micropapers[&dated.name]).to_lowercase(),
            row: self.micropaper_row(dated),
        };
        let (new, seen): (Vec<&Dated>, Vec<&Dated>) =
            read.micropapers.iter().partition(|dated| new.contains(&dated.name));
        let found = |heading: &str, of: Vec<&Dated>| {
            (!of.is_empty()).then(|| Found { heading: heading.to_owned(), rows: of.into_iter().map(sought).collect() })
        };
        let lists = [found("New to you", new), found("Seen", seen)].into_iter().flatten().collect();
        vec![Part::Search { label: "Find a micropaper".to_owned(), lists }]
    }

    /// A micropaper in a list. Where a belief under it has fallen since, it says which way the numbers went.
    fn micropaper_row(&self, dated: &Dated) -> Row {
        let micropaper = &self.read.tree.micropapers[&dated.name];
        let fell = dated.sections.iter().flat_map(|since| &since.shifted).find(|shifted| shifted.fell());
        let day = words::day(micropaper.written.at, self.read.tree.at);
        Row {
            title: words::sentence(micropaper.title.as_str()),
            facts: std::iter::once(day).chain(fell.map(|of| words::fell(of.then, of.now))).collect(),
            value: None,
            to: self.to(Sight::Micropaper(dated.name.clone())),
        }
    }

    /// One micropaper: how many of its findings rest on a belief that has fallen, the question, its sections in order,
    /// what is still open and what it builds on. Its title is the page's.
    fn micropaper(&self, name: &str) -> (Vec<String>, Vec<Part>) {
        let read = self.read;
        let Some(dated) = read.micropapers.iter().find(|dated| dated.name == name) else {
            let words = format!("This store holds no micropaper {name} at this instant.");
            return (Vec::new(), vec![Part::Sentence { words }]);
        };
        let micropaper = &read.tree.micropapers[name];
        let fallen = dated.fallen();
        let fallen =
            (fallen > 0).then(|| Part::Note { words: words::fallen(fallen, micropaper.findings().count()) + "." });
        let asks = Part::Sentence { words: micropaper.asks.as_str().to_owned() };
        let sections = micropaper.sections().zip(&dated.sections).map(|(section, since)| match section {
            Section::Finding(finding) => self.finding(finding, since),
            Section::Telling(telling) => self.telling(telling, since),
        });
        let claims = micropaper.claims();
        let open = read.tests.iter().filter(|of| claims.contains(&of.claim.as_str()));
        let open = open.flat_map(|of| of.rows().map(|test| (of.claim.as_str(), test)));
        let open = open.map(|(claim, test)| {
            let title = words::title(claim, &read.tree.claims[claim]);
            self.test(claim, test, title, vec![words::named(&test.evidence)])
        });
        let builds_on = micropaper.builds_on.iter().map(|on| words_alone(words::sentence(on.as_str())));
        let after = [list("Still open", AMONG, open.collect()), list("It builds on", FEW, builds_on.collect())];
        let parts = fallen.into_iter().chain([asks]).chain(sections).chain(after.into_iter().flatten()).collect();
        let written = &micropaper.written;
        (vec![words::day(written.at, read.tree.at), format!("by {}", written.by)], parts)
    }

    /// A finding under its statement: its picture, the claims it rests on, and a sign where one of them has fallen or a
    /// number was corrected since it was written.
    fn finding(&self, finding: &Finding, since: &Since) -> Part {
        let mut parts = self.picture(&finding.picture);
        let rows =
            finding.claims.iter().map(|claim| match since.shifted.iter().find(|shifted| shifted.claim == *claim) {
                Some(Shifted { then, .. }) => self.belief_row(claim, then.point, vec![words::then(*then)]),
                None => self.belief_row(claim, None, Vec::new()),
            });
        parts.push(Part::Rows { heading: None, rows: rows.collect(), cut: Cut::After { rows: AMONG } });
        let fell = since.shifted.iter().any(Shifted::fell).then(|| words::TOO_MUCH.to_owned());
        parts.extend(fell.into_iter().chain(self.corrected(since)).map(|words| Part::Note { words }));
        Part::Chapter { heading: finding.says.as_str().to_owned(), parts }
    }

    fn telling(&self, telling: &Telling, since: &Since) -> Part {
        let mut parts = vec![Part::Sentence { words: telling.words.as_str().to_owned() }];
        parts.extend(telling.pictures.iter().flat_map(|picture| self.picture(picture)));
        parts.extend(self.corrected(since).map(|words| Part::Note { words }));
        Part::Chapter { heading: telling.heading.as_str().to_owned(), parts }
    }

    fn corrected(&self, since: &Since) -> Option<String> {
        since.corrected.map(|at| words::corrected(at, self.read.tree.at) + ".")
    }

    /// A picture of a micropaper, as `finding::draw` drew it. Under a film stands the way to the run that made it.
    fn picture(&self, picture: &dialectic::record::Picture) -> Vec<Part> {
        let read = self.read;
        let rows = |rows: Vec<Row>| Part::Rows { heading: None, rows, cut: Cut::After { rows: FEW } };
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
                let bars = bars.iter().map(|bar| Row {
                    title: words::sentence(bar.label.as_str()),
                    facts: if differ { vec![words::sentence(on(bar.number))] } else { Vec::new() },
                    value: Some(Value {
                        words: words::amount(&bar.number.measurement.of),
                        place: bar.share,
                        was: None,
                        could: Vec::new(),
                    }),
                    to: self.to(Sight::Run(bar.number.run.to_owned())),
                });
                vec![Part::Note { words: caption }, rows(bars.collect())]
            }
            Drawing::Apart(numbers) => {
                let numbers = numbers.iter().map(|(label, number)| Row {
                    title: format!("{}: {}", label.as_str(), words::amount(&number.measurement.of)),
                    facts: vec![words::sentence(number.measurement.of.quantity.as_str())],
                    value: None,
                    to: self.to(Sight::Run(number.run.to_owned())),
                });
                vec![Part::Note { words: words::APART.to_owned() }, rows(numbers.collect())]
            }
            Drawing::Film { run, film } => {
                let made = Row {
                    title: "The run that made it".to_owned(),
                    facts: vec![words::state(&read.tree.runs[run], read.tree.at)],
                    value: None,
                    to: self.to(Sight::Run(run.to_owned())),
                };
                vec![filmed(film, run), rows(vec![made])]
            }
            Drawing::Unread => vec![Part::Note { words: words::UNREAD.to_owned() }],
        }
    }

    /// A run that is going, by what it tests.
    fn going(&self, name: &str) -> Row {
        let read = self.read;
        let run = &read.tree.runs[name];
        let mut claims: Vec<String> = Vec::new();
        for exhibit in run.tests.iter().filter_map(|id| Exhibit::of(read, id)) {
            let title = words::title(exhibit.claim, &read.tree.claims[exhibit.claim]);
            if !claims.contains(&title) {
                claims.push(title);
            }
        }
        Row {
            title: words::testing(name, &claims),
            facts: vec![words::since(run, read.tree.at), format!("run {name}")],
            value: None,
            to: self.to(Sight::Run(name.to_owned())),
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
        let tested = run.tests.iter().filter_map(|id| Exhibit::of(read, id)).map(|exhibit| Row {
            title: words::exhibit(&exhibit, seen).0,
            facts: vec![words::title(exhibit.claim, &read.tree.claims[exhibit.claim])],
            value: None,
            to: self.to(Sight::Evidence { claim: exhibit.claim.to_owned(), id: exhibit.evidence.id.clone() }),
        });
        parts.extend(list("What it tests", FEW, tested.collect()));
        let measured = run.measurements.iter().map(|m| words::measurement(m, seen));
        parts.extend(list("Measured", FEW, said(measured)));
        let films: Vec<Part> = run.films.iter().map(|film| filmed(film, name)).collect();
        parts.extend((!films.is_empty()).then(|| Part::Chapter { heading: "It made".to_owned(), parts: films }));
        let command = (run.command.clone(), words::launch(run, seen));
        parts.extend(list("What it ran", FEW, said(std::iter::once(command))));
        parts
    }

    /// Every claim: those that moved since the person looked, and the others, the most useful first.
    fn beliefs(&self, looked: Option<Instant>, moved: &[Change]) -> Vec<Part> {
        let others = self.read.by_usefulness.iter().filter(|name| moved.iter().all(|change| change.claim != **name));
        let others = others.map(|name| self.belief_row(name, None, Vec::new())).collect();
        let still = moved.is_empty();
        let moved = moved.iter().map(|change| self.moved(change)).collect();
        let since = looked.map_or("Moved since they were stated", |_| "Moved since you looked");
        let whole = |heading: Option<&str>, rows: Vec<Row>| {
            (!rows.is_empty()).then(|| Part::Rows { heading: heading.map(str::to_owned), rows, cut: Cut::Nowhere })
        };
        [whole(Some(since), moved), whole((!still).then_some("The others"), others)].into_iter().flatten().collect()
    }

    /// One claim: how sure we are, how the belief came there, what it rests on, what would change it, and what hangs on
    /// it. Its sentence is the page's title.
    fn belief(&self, name: &str) -> Vec<Part> {
        let read = self.read;
        let Some(context) = Context::of(read, name) else {
            return vec![Part::Sentence { words: format!("This store holds no claim {name} at this instant.") }];
        };
        let (tree, numbers, seen) = (&read.tree, context.numbers, read.tree.at);
        let sure = words::sure(numbers.belief);
        let words = format!("{sure}. {}", words::standing(numbers, tree.goal.as_ref()));
        let mut parts = vec![Part::Sentence { words }];
        match &context.claim.kind {
            Kind::Leaf(leaf) => {
                let picture = Picture::of(context.claim, leaf, &numbers.course, seen);
                let began = Row {
                    title: words::prior(&leaf.prior),
                    facts: vec![words::sentence(&leaf.prior.why)],
                    value: Some(at_place(words::chance(leaf.prior.p), leaf.prior.p)),
                    to: To::Nowhere,
                };
                let rests = context.moved.iter().map(|exhibit| self.evidence_row(exhibit)).chain([began]).collect();
                let idle = context.idle.iter().map(|exhibit| self.evidence_row(exhibit)).collect();
                let tests = context.open.iter().filter_map(|exhibit| match exhibit.stands {
                    Stands::Open(test) => {
                        let title = format!("Test {}", words::named(exhibit.evidence));
                        Some(self.test(name, test, title, Vec::new()))
                    }
                    Stands::Read(_) | Stands::Aside => None,
                });
                let others = rivals(leaf).iter().map(|rival| words_alone(words::sentence(rival))).collect();
                parts.push(Part::Belief { belief: belief(&picture) });
                parts.extend(list("What it rests on", FEW, rests));
                // What is said of the claim itself changes how its evidence is counted, and so where the line stands.
                let counted = said(context.remarks.iter().map(|remark| words::remark(remark, seen)));
                parts.extend(list("How it is counted", FEW, counted));
                parts.extend(list("Read, and moved nothing", 0, idle));
                parts.extend(list("What would change it", FEW, tests.collect()));
                parts.extend(list("What else could explain it", FEW, others));
            }
            Kind::Parent(parent) => {
                let rests = parent.parts.iter().map(|part| self.belief_row(part, None, Vec::new())).collect();
                parts.extend(list(words::rule(parent.rule), FEW, rests));
            }
        }
        let told = read.micropapers.iter().filter(|dated| tree.micropapers[&dated.name].claims().contains(&name));
        let above = context
            .above
            .iter()
            .map(|above: &Above<'_>| self.belief_row(above.parent, None, vec![words::sentence(words::edge(above))]));
        let named = tree.goal.as_ref().filter(|_| context.up.as_ref().is_some_and(Vec::is_empty));
        let named = named.map(|_| words_alone(words::purpose(&context).to_owned()));
        let beneath = context.beneath.iter().map(|child| self.belief_row(child, None, Vec::new()));
        let around = [
            list("What hangs on it", FEW, named.into_iter().chain(above).collect()),
            list("What bears on it", FEW, beneath.collect()),
            list("Where it is told", FEW, told.map(|dated| self.micropaper_row(dated)).collect()),
            Some(Part::Named { name: name.to_owned() }),
        ];
        parts.extend(around.into_iter().flatten());
        parts
    }

    /// A piece of evidence in the list of its claim: what it is, and where it took the belief.
    fn evidence_row(&self, exhibit: &Exhibit<'_>) -> Row {
        let seen = self.read.tree.at;
        let to = self.to(Sight::Evidence { claim: exhibit.claim.to_owned(), id: exhibit.evidence.id.clone() });
        match exhibit.stands {
            Stands::Read(step) if words::chance(step.from) != words::chance(step.to) => Row {
                title: words::sentence(&words::piece(step, seen)),
                facts: vec![words::was(step.from), words::named(exhibit.evidence)],
                value: Some(Value { was: Some(step.from), ..at_place(words::chance(step.to), step.to) }),
                to,
            },
            Stands::Read(_) | Stands::Open(_) | Stands::Aside => {
                let (title, facts) = words::exhibit(exhibit, seen);
                Row { title, facts: vec![facts], value: None, to }
            }
        }
    }

    /// An open test of `claim`: where the belief stands, and where a no and a yes would leave it.
    fn test(&self, claim: &str, test: &OpenTest, title: String, facts: Vec<String>) -> Row {
        let now = self.read.claims[claim].belief.low;
        let id = test.evidence.id.clone();
        let runs = Exhibit::of(self.read, &id).and_then(|exhibit| words::tested_by(&exhibit.runs));
        Row {
            title,
            facts: facts.into_iter().chain(runs).collect(),
            value: Some(Value {
                could: vec![test.after.failed, test.after.held],
                ..at_place(words::either(test), now)
            }),
            to: self.to(Sight::Evidence { claim: claim.to_owned(), id }),
        }
    }

    /// One piece of evidence: what it did, the claim it bears on, and what the store says of it in the order it happened.
    fn evidence(&self, claim: &str, id: &str) -> Vec<Part> {
        let read = self.read;
        let Some(exhibit) = Exhibit::of(read, id).filter(|exhibit| exhibit.claim == claim) else {
            return vec![Part::Sentence {
                words: format!("This store holds no evidence {id} on the claim {claim} at this instant."),
            }];
        };
        let told = words::told(&exhibit, read.tree.at).into_iter().map(|told| Row {
            title: told.said,
            facts: vec![told.under].into_iter().filter(|under| !under.is_empty()).collect(),
            value: None,
            // The launch of a run leads to the run.
            to: told.run.map_or(To::Nowhere, |run| self.to(Sight::Run(run.to_owned()))),
        });
        let after = [
            list("What it bears on", FEW, vec![self.belief_row(exhibit.claim, None, Vec::new())]),
            list("What was written", FEW, told.collect()),
        ];
        let did = Part::Sentence { words: words::did(&exhibit, read.tree.at) };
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

    fn to(&self, sight: Sight) -> To {
        let to = self.page.to(sight);
        let href = to.href();
        if to != *self.page && self.open.contains(&to) { To::Open { href } } else { To::Page { href } }
    }

    fn moved(&self, change: &Change) -> Row {
        self.belief_row(&change.claim, Some(change.was), vec![words::was(change.was)])
    }

    /// A claim in a list, with its number, where that stood before, and how well it was tested.
    fn belief_row(&self, name: &str, was: Option<f64>, facts: Vec<String>) -> Row {
        let numbers = &self.read.claims[name];
        let belief = numbers.belief;
        let tested = words::sentence(&words::confidence(numbers.confidence));
        Row {
            title: words::title(name, &self.read.tree.claims[name]),
            facts: facts.into_iter().chain([tested]).collect(),
            value: Some(Value {
                was,
                // Of an interval the bar ends at the low end, and the line stands at the high one.
                could: if belief.point.is_some() { Vec::new() } else { vec![belief.high] },
                ..at_place(words::number(belief), belief.point.unwrap_or(belief.low))
            }),
            to: self.to(Sight::Belief(name.to_owned())),
        }
    }
}

fn at_place(words: String, place: f64) -> Value {
    Value { words, place, was: None, could: Vec::new() }
}

/// Every word of a micropaper that a person could look for it by.
fn words_of(micropaper: &Micropaper) -> String {
    let sections = micropaper.sections().flat_map(|section| match section {
        Section::Finding(finding) => vec![finding.says.as_str()],
        Section::Telling(telling) => vec![telling.heading.as_str(), telling.words.as_str()],
    });
    [micropaper.title.as_str(), micropaper.asks.as_str()].into_iter().chain(sections).collect::<Vec<_>>().join(" ")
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

/// Rows under a heading, folded after the first `few`, and nothing where there are none.
fn list(heading: &str, few: u16, rows: Vec<Row>) -> Option<Part> {
    let heading = Some(heading.to_owned());
    (!rows.is_empty()).then_some(Part::Rows { heading, rows, cut: Cut::After { rows: few } })
}

fn words_alone(title: String) -> Row {
    Row { title, facts: Vec::new(), value: None, to: To::Nowhere }
}

fn said(rows: impl Iterator<Item = (String, String)>) -> Vec<Row> {
    rows.map(|(title, facts)| Row { facts: vec![facts], ..words_alone(title) }).collect()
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
