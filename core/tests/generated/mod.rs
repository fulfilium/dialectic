//! A store of the size a project reaches, made by the program that needs it: 300 claims in 2,000 objects, always with the
//! same records. It invents a project that keeps twenty heat pumps in twenty houses.

use std::path::Path;

use dialectic::Error;
use dialectic::record::{Correlation, Rule, Scope};
use dialectic::scale::{LABELS, Step};
use dialectic::schema::{On, Record, Verdict, event};
use dialectic::store::{self, Store};
use dialectic::worth::goal;
use prodrome_fpl::fpl::{Instant, mk_ref, parse_iso};

/// How many claims the store holds.
pub const CLAIMS: usize = 300;
/// How many objects it holds.
pub const OBJECTS: usize = 2000;
/// The claims composed of others: the first claims, which the goal names.
const PARENTS: usize = 15;
const RIVAL: &str = "the house was warm for another reason";

/// A small generator of numbers in [0, 1), so that a law over random cases needs no dependency.
pub struct Xorshift(pub u64);

impl Xorshift {
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() * n as f64) as usize
    }
}

pub fn name(k: usize) -> String {
    format!("house-{}-stays-warm-in-week-{}", k % 20, k / 20)
}

/// Writes the store into the new directory `dir`, with the list of its objects that a browser reads.
pub fn write(dir: &Path) -> Result<Store, Error> {
    store::init(dir)?;
    let mut rng = Xorshift(0x9e3779b97f4a7c15);
    let start = parse_iso("2026-01-01T00:00:00").map_err(|e| Error(e.0))?;
    let mut events = Vec::new();
    let mut say = |name: String, record: Record| {
        let at: Instant = start + std::time::Duration::from_secs(3600 * events.len() as u64);
        events.push(event(&name, at, "ada", &record)?);
        Ok::<(), Error>(())
    };
    let cell = |k: usize| format!("winter-{k}");

    for k in PARENTS..CLAIMS {
        let claim = Record::Claim {
            says: format!("the heat pump keeps house {} at 20 degrees in week {} of the winter", k % 20, k / 20),
            prior: 100 + rng.below(800) as i64,
            why: "the maker's data sheet says so".into(),
            cells: (0..6).map(cell).collect(),
            rivals: vec![RIVAL.into()],
            delivers: 500,
        };
        say(name(k), claim)?;
    }
    for k in 0..PARENTS {
        let parent = Record::Parent {
            says: format!("house {k} is warm all winter"),
            rule: [Rule::All, Rule::Any][k % 2],
            parts: (1..4).map(|week| name(k + 20 * week)).collect(),
            correlation: [Correlation::Independent, Correlation::Correlated][k / 2 % 2],
            delivers: 800,
        };
        say(name(k), parent)?;
    }
    let parts = (0..PARENTS).map(|k| mk_ref(name(k)).map_err(|e| Error(e.0))).collect::<Result<_, _>>()?;
    say("goal".into(), Record::Goal { term: goal(Rule::All, parts, Some(-1.0)).map_err(|e| Error(e.0))? })?;
    // Each claim that no parent names serves the one twenty before it, so the edges are chains up to twelve long.
    for k in 80..CLAIMS {
        let (child, parent) = (name(k), name(k - 20));
        say(format!("{child}>{parent}"), Record::Serve { child, parent, weight: 100 + rng.below(900) as i64 })?;
    }

    // A round is a line registered and read, a line still open, a reading and a paper: five objects.
    let left = OBJECTS - 1 - CLAIMS - 1 - (CLAIMS - 80);
    for k in 0..left {
        let on = |rng: &mut Xorshift| On {
            claim: name(PARENTS + rng.below(CLAIMS - PARENTS)),
            cell: cell(rng.below(6)),
            group: format!("log-{}", rng.below(400)),
            seeds: 1 + rng.below(6) as u32,
        };
        let step = |rng: &mut Xorshift| Step::written(LABELS[rng.below(LABELS.len())]).expect("a label of the scale");
        let round = k / 5;
        let line = |on: On, rng: &mut Xorshift| Record::Prediction {
            on,
            rival: RIVAL.into(),
            held_if_claim: 500 + rng.below(450) as i64,
            held_if_rival: 50 + rng.below(450) as i64,
        };
        let (id, record) = match k % 5 {
            0 => (format!("line-{round}"), line(on(&mut rng), &mut rng)),
            1 => {
                let verdict = [Verdict::Held, Verdict::Failed][rng.below(2)];
                (format!("line-{round}"), Record::Outcome { verdict, concerns: vec![] })
            }
            2 => (format!("open-{round}"), line(on(&mut rng), &mut rng)),
            3 => {
                (format!("seen-{round}"), Record::Reading { on: on(&mut rng), ratio: step(&mut rng), concerns: vec![] })
            }
            _ => (
                format!("paper-{round}"),
                Record::Paper { on: on(&mut rng), ratio: step(&mut rng), scope: Scope::Near, concerns: vec![] },
            ),
        };
        say(id, record)?;
    }
    let store = store::open(dir);
    store.append_all(events).map_err(|e| Error(e.why.to_string()))?;
    store.manifest().map_err(|e| Error(e.to_string()))?;
    Ok(store)
}
