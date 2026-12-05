//! The store's schema, declared as text, and the records that the commands write as its events (docs/design.typ,
//! "Records in a store").
//!
//! A Prodrome store is opened at a schema, and no object names one, so `dialectic init` writes the schema's text beside
//! the store's objects, and its name is the SHA-256 of that text. Every event names its entity in `name`, says when its
//! writer thought it was in `at`, and who wrote it in `actor`, so no record has a field for its author. An entity is of
//! one kind, the kind of its events: a claim (`Claimed`), a parent claim (`Composed`), a prediction (`Predicted` or
//! `Recalled`, then `Settled`, `Counted`, `Tuned` and `Voided`), a reading (`Observed`), a paper (`Cited`), a run (`Launched`), a
//! lineage of groups (`Chained`), a pool of cells (`Pooled`) or the goal (`Aimed`).
//!
//! A prediction's `phase` only climbs: `registered` below `held`, `failed` and `counted`, which are incomparable, so the
//! store refuses a second outcome and two outcomes written apart read as a conflict. A claim's cells and rivals, an
//! entry's concerns, a lineage's groups and a pool's members are sets that only grow. Every other register takes the last write, and two writes that do not see
//! each other are a conflict until a write that has seen both.
//!
//! The declared types have no real number, so a prior, a probability and a delivery are integers in thousandths (0.3 is
//! 300), and the goal is the text of a Prodrome term. The reading checks their ranges and parses the term
//! (`reading::tree`); a command writes only what that check accepts (`store::write`).

use std::sync::LazyLock;

use prodrome_data::event::Hash;
use prodrome_data::instant::{Instant, datetime_of};
use prodrome_data::literal::Value;
use prodrome_data::schema::Schema;
use prodrome_declared::{Declaration, Declared, Event, Field, Form, Poset, Register, Type, Write};
use prodrome_fpl::fpl::print_term;
use prodrome_term::term::Term;

use crate::reading::Error;
use crate::record::{Concern, Correlation, Rule, Scope};
use crate::scale::{LABELS, Step};

/// The phases of a prediction, from its registration to its outcome.
pub const PHASES: [&str; 4] = ["counted", "failed", "held", "registered"];

/// The schema as a form: its events, each with its fields in order, and its registers.
pub fn form() -> Form {
    let text = || Type::Text;
    let integer = || Type::Integer;
    let choice = |alternatives: &[&str]| Type::Enum(alternatives.iter().map(|a| (*a).to_owned()).collect());
    let concerns = || Type::List(Box::new(choice(&["asymmetric", "selective"])));
    let ratio = || choice(&LABELS);
    let phase = || choice(&PHASES);
    let on = || vec![("claim", text()), ("cell", text()), ("group", text()), ("seeds", integer())];
    let events: Vec<(&str, Vec<(&str, Type)>)> = vec![
        ("Aimed", vec![("term", text())]),
        ("Chained", vec![("groups", Type::List(Box::new(text())))]),
        (
            "Cited",
            [on(), vec![("ratio", ratio()), ("scope", choice(&["far", "near", "same"])), ("concerns", concerns())]]
                .concat(),
        ),
        (
            "Claimed",
            vec![
                ("says", text()),
                ("prior", integer()),
                ("why", text()),
                ("cells", Type::List(Box::new(text()))),
                ("rivals", Type::List(Box::new(text()))),
                ("delivers", integer()),
            ],
        ),
        (
            "Composed",
            vec![
                ("says", text()),
                ("rule", choice(&["all", "any"])),
                ("parts", Type::List(Box::new(text()))),
                ("correlation", choice(&["correlated", "independent", "unmarked"])),
                ("delivers", integer()),
            ],
        ),
        ("Counted", vec![("phase", phase()), ("held", integer()), ("failed", integer()), ("concerns", concerns())]),
        ("Launched", vec![("group", text()), ("tests", Type::List(Box::new(Type::Reference))), ("command", text())]),
        ("Observed", [on(), vec![("ratio", ratio()), ("concerns", concerns())]].concat()),
        ("Pooled", vec![("members", Type::List(Box::new(text())))]),
        (
            "Predicted",
            [
                on(),
                vec![("rival", text()), ("held_if_claim", integer()), ("held_if_rival", integer()), ("phase", phase())],
            ]
            .concat(),
        ),
        (
            "Recalled",
            [on(), vec![("rival", text()), ("ratio", ratio()), ("phase", phase()), ("concerns", concerns())]].concat(),
        ),
        ("Settled", vec![("phase", phase()), ("concerns", concerns())]),
        ("Tuned", vec![("reason", text())]),
        ("Voided", vec![("reason", text())]),
    ];
    let mut registers: Vec<Register> = Vec::new();
    let mut register = |name: &str, order: Poset, inflationary: bool, field: &str| {
        let writes = events
            .iter()
            .filter(|(_, fields)| fields.iter().any(|(f, _)| *f == field))
            .map(|(event, _)| Write { event: (*event).to_owned(), field: field.to_owned() })
            .collect();
        registers.push(Register { name: name.to_owned(), order, inflationary, writes });
    };
    for field in [
        "cell",
        "claim",
        "command",
        "correlation",
        "delivers",
        "group",
        "held_if_claim",
        "held_if_rival",
        "parts",
        "prior",
        "ratio",
        "rival",
        "rule",
        "says",
        "scope",
        "seeds",
        "term",
        "tests",
        "why",
    ] {
        register(field, Poset::Discrete, false, field);
    }
    for field in ["cells", "concerns", "groups", "members", "rivals"] {
        register(field, Poset::Inclusion, true, field);
    }
    let covers = ["counted", "failed", "held"].map(|settled| ("registered".to_owned(), settled.to_owned())).to_vec();
    register("phase", Poset::Machine(covers), true, "phase");
    register("runs_failed", Poset::Discrete, false, "failed");
    register("runs_held", Poset::Discrete, false, "held");
    let stamp = [("name", text()), ("at", Type::Instant), ("actor", text())];
    Form {
        key: "name".to_owned(),
        events: events
            .into_iter()
            .map(|(name, fields)| Event {
                name: name.to_owned(),
                fields: stamp
                    .iter()
                    .cloned()
                    .chain(fields)
                    .map(|(name, ty)| Field { name: name.to_owned(), ty })
                    .collect(),
            })
            .collect(),
        registers,
    }
}

/// The schema, admitted once.
pub fn declaration() -> &'static Declaration {
    static ADMITTED: LazyLock<Declaration> =
        LazyLock::new(|| Declaration::admit(&form().print()).expect("dialectic's schema keeps Prodrome's laws"));
    &ADMITTED
}

/// What a piece of evidence bears on: a claim, the cell it was measured in, the group of runs it reads, and the
/// independent units (seeds) it rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct On {
    /// The claim.
    pub claim: String,
    /// The cell of the claim's scope.
    pub cell: String,
    /// The group of runs it reads; evidence from one group counts once in each direction.
    pub group: String,
    /// The independent units it rests on.
    pub seeds: u32,
}

/// The outcome of a line read as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The line held.
    Held,
    /// The line failed.
    Failed,
}

impl Verdict {
    fn phase(self) -> &'static str {
        match self {
            Verdict::Held => "held",
            Verdict::Failed => "failed",
        }
    }
}

/// One record, as a command writes it. Probabilities, priors and deliveries are in thousandths.
#[derive(Clone, Debug)]
pub enum Record {
    /// A claim tested directly (`Claimed`). Writing it again revises it; its cells and rivals only grow.
    Claim {
        /// What it says.
        says: String,
        /// The prior, in thousandths.
        prior: i64,
        /// Why the prior is what it is.
        why: String,
        /// The cells of its scope.
        cells: Vec<String>,
        /// The rival explanations its tests are tested against.
        rivals: Vec<String>,
        /// What the goal gets if it holds, in thousandths; 0 for a claim the goal does not name.
        delivers: i64,
    },
    /// A claim composed of others (`Composed`).
    Parent {
        /// What it says.
        says: String,
        /// How its parts compose.
        rule: Rule,
        /// Its parts.
        parts: Vec<String>,
        /// What is known of how the parts are correlated.
        correlation: Correlation,
        /// What the goal gets if it holds, in thousandths.
        delivers: i64,
    },
    /// A prediction registered before its run, with its two probabilities in thousandths (`Predicted`).
    Prediction {
        /// What it bears on.
        on: On,
        /// The rival it is tested against, one of the claim's rivals.
        rival: String,
        /// P(held | claim).
        held_if_claim: i64,
        /// P(held | rival).
        held_if_rival: i64,
    },
    /// A prediction registered before probabilities were asked for, recorded with its outcome and the coarse ratio
    /// that outcome carries (`Recalled`).
    Recall {
        /// What it bears on.
        on: On,
        /// The rival it was tested against.
        rival: String,
        /// The coarse ratio of its outcome.
        ratio: Step,
        /// Its outcome.
        verdict: Verdict,
        /// What GRADE would mark against it.
        concerns: Vec<Concern>,
    },
    /// The outcome of a registered prediction, read as a whole (`Settled`).
    Outcome {
        /// The outcome.
        verdict: Verdict,
        /// What GRADE would mark against it.
        concerns: Vec<Concern>,
    },
    /// The outcome of a registered prediction, read on each of several runs (`Counted`).
    Count {
        /// The runs on which it held.
        held: u32,
        /// The runs on which it failed.
        failed: u32,
        /// What GRADE would mark against it.
        concerns: Vec<Concern>,
    },
    /// A result read without a registered line, with a coarse ratio (`Observed`).
    Reading {
        /// What it bears on.
        on: On,
        /// Its ratio.
        ratio: Step,
        /// What GRADE would mark against it.
        concerns: Vec<Concern>,
    },
    /// A paper: its ratio in its own scope, and how far that scope is (`Cited`).
    Paper {
        /// What it bears on.
        on: On,
        /// Its ratio in its own scope.
        ratio: Step,
        /// How far its scope is from the claim's.
        scope: Scope,
        /// What GRADE would mark against it.
        concerns: Vec<Concern>,
    },
    /// Groups of runs that are one lineage: made one after another on one question, each informed by the last
    /// (`Chained`). Writing it again under the same name adds groups.
    Lineage {
        /// The groups. A group named by two lineages joins them (`reading::tree`).
        groups: Vec<String>,
    },
    /// Cells that are one pool: samples of one system under one learner configuration, so that evidence on them is
    /// one sample (`Pooled`). Writing it again under the same name adds cells.
    Pool {
        /// The cells. A cell named by two pools joins them (`reading::tree`).
        cells: Vec<String>,
    },
    /// A mark on a prediction: it was registered after its method was tuned on the cell it tests (`Tuned`).
    Tuning {
        /// What the forecaster had seen in the cell, and what it changed in response.
        reason: String,
    },
    /// A withdrawal of a prediction whose test will never be read: its runs were invalidated, or were never made
    /// (`Voided`). It is written only while the prediction has no outcome, and no outcome follows it.
    Void {
        /// Why the test cannot be read.
        reason: String,
    },
    /// A launch of runs (`Launched`).
    Run {
        /// The group its runs belong to.
        group: String,
        /// The registrations of the predictions it tests: their objects' names, so that its record could not have
        /// been written before them.
        tests: Vec<Hash>,
        /// The command it ran.
        command: String,
    },
    /// The goal: a Prodrome term over the claims (`Aimed`).
    Goal {
        /// The term.
        term: Term,
    },
}

fn texts(items: &[String]) -> Value {
    Value::Tuple(items.iter().map(Value::str).collect())
}

fn concerns(items: &[Concern]) -> Value {
    Value::Tuple(
        items
            .iter()
            .map(|c| match c {
                Concern::Asymmetric => Value::str("asymmetric"),
                Concern::Selective => Value::str("selective"),
            })
            .collect(),
    )
}

fn on(on: &On) -> Vec<(&'static str, Value)> {
    vec![
        ("claim", Value::str(&on.claim)),
        ("cell", Value::str(&on.cell)),
        ("group", Value::str(&on.group)),
        ("seeds", Value::int(on.seeds.into())),
    ]
}

/// The event that writes `record` to the entity `name`, dated `at` and written by `actor`.
///
/// # Errors
///
/// An actor name that is not `^[a-z][a-z0-9_-]*$`, or an instant outside the years 1 to 9999.
pub fn event(name: &str, at: Instant, actor: &str, record: &Record) -> Result<Declared, Error> {
    let (constructor, fields): (&str, Vec<(&str, Value)>) = match record {
        Record::Claim { says, prior, why, cells, rivals, delivers } => (
            "Claimed",
            vec![
                ("says", Value::str(says)),
                ("prior", Value::int(*prior)),
                ("why", Value::str(why)),
                ("cells", texts(cells)),
                ("rivals", texts(rivals)),
                ("delivers", Value::int(*delivers)),
            ],
        ),
        Record::Parent { says, rule, parts, correlation, delivers } => (
            "Composed",
            vec![
                ("says", Value::str(says)),
                (
                    "rule",
                    Value::str(match rule {
                        Rule::All => "all",
                        Rule::Any => "any",
                    }),
                ),
                ("parts", texts(parts)),
                (
                    "correlation",
                    Value::str(match correlation {
                        Correlation::Unmarked => "unmarked",
                        Correlation::Independent => "independent",
                        Correlation::Correlated => "correlated",
                    }),
                ),
                ("delivers", Value::int(*delivers)),
            ],
        ),
        Record::Prediction { on: o, rival, held_if_claim, held_if_rival } => (
            "Predicted",
            [
                on(o),
                vec![
                    ("rival", Value::str(rival)),
                    ("held_if_claim", Value::int(*held_if_claim)),
                    ("held_if_rival", Value::int(*held_if_rival)),
                    ("phase", Value::str("registered")),
                ],
            ]
            .concat(),
        ),
        Record::Recall { on: o, rival, ratio, verdict, concerns: c } => (
            "Recalled",
            [
                on(o),
                vec![
                    ("rival", Value::str(rival)),
                    ("ratio", Value::str(ratio.label())),
                    ("phase", Value::str(verdict.phase())),
                    ("concerns", concerns(c)),
                ],
            ]
            .concat(),
        ),
        Record::Outcome { verdict, concerns: c } => {
            ("Settled", vec![("phase", Value::str(verdict.phase())), ("concerns", concerns(c))])
        }
        Record::Count { held, failed, concerns: c } => (
            "Counted",
            vec![
                ("phase", Value::str("counted")),
                ("held", Value::int((*held).into())),
                ("failed", Value::int((*failed).into())),
                ("concerns", concerns(c)),
            ],
        ),
        Record::Reading { on: o, ratio, concerns: c } => {
            ("Observed", [on(o), vec![("ratio", Value::str(ratio.label())), ("concerns", concerns(c))]].concat())
        }
        Record::Paper { on: o, ratio, scope, concerns: c } => (
            "Cited",
            [
                on(o),
                vec![
                    ("ratio", Value::str(ratio.label())),
                    (
                        "scope",
                        Value::str(match scope {
                            Scope::Same => "same",
                            Scope::Near => "near",
                            Scope::Far => "far",
                        }),
                    ),
                    ("concerns", concerns(c)),
                ],
            ]
            .concat(),
        ),
        Record::Run { group, tests, command } => (
            "Launched",
            vec![
                ("group", Value::str(group)),
                ("tests", Value::Tuple(tests.iter().map(|h| Value::str(h.as_str())).collect())),
                ("command", Value::str(command)),
            ],
        ),
        Record::Lineage { groups } => ("Chained", vec![("groups", texts(groups))]),
        Record::Pool { cells } => ("Pooled", vec![("members", texts(cells))]),
        Record::Tuning { reason } => ("Tuned", vec![("reason", Value::str(reason))]),
        Record::Void { reason } => ("Voided", vec![("reason", Value::str(reason))]),
        Record::Goal { term } => ("Aimed", vec![("term", Value::str(print_term(term)))]),
    };
    let at = datetime_of(at).map_err(|e| Error(e.to_string()))?;
    let stamp = [("name", Value::str(name)), ("at", Value::Datetime(at)), ("actor", Value::str(actor))];
    let value = Value::call(
        constructor,
        stamp.into_iter().chain(fields).map(|(field, value)| (field.to_owned(), value)).collect(),
    );
    Declared::from_value(declaration(), &value).map_err(|e| Error(e.to_string()))
}
