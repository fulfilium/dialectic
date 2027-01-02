//! Dialectic keeps a research project's claims, predictions and evidence as records in a Prodrome store, and computes
//! from a reading of the store each claim's belief, its confidence, its usefulness to a goal, and the price of a test
//! (docs/design.typ).
//!
//! - Records are events of a declared schema (`schema`), each written by one command under its writer's actor
//!   (`store::write`). A tree is built from the store's reading at an instant, and checked there (`reading::tree`).
//! - Belief is a probability: a recorded prior updated by Bayes' rule in log-odds, each piece of evidence a likelihood
//!   ratio against a named rival (`belief`). Evidence from one group of runs counts once in each direction. A parent
//!   claim's belief is the Fréchet interval over its parts, with a point only where correlations are marked (`bounds`).
//!   It is computed in each reading, never stored.
//! - Confidence is GRADE's rating, computed from the record and reported in the IPCC's words (`grade`, `scale`).
//! - The numbers and orders of one reading are one value (`weighed`), which a view looks them up in.
//! - What is new to a reader is the difference of two readings (`news`).
//! - Usefulness and price are Prodrome terms in FPL, read by Prodrome's evaluator (`worth`).
//! - Proposals, the actions not yet taken, are ranked by the value they add to the goal per hour of cost (`plan`).
//! - Forecasts implied by registered predictions are scored by Brier's rule against the base rate (`score`).
//!
//! ```
//! use dialectic::schema::{On, Record, event};
//! use dialectic::{reading, store};
//!
//! let dir = std::env::temp_dir().join(format!("dialectic-doc-{}", std::process::id()));
//! let _ = std::fs::remove_dir_all(&dir);
//! store::init(&dir)?;
//! let s = store::open(&dir);
//! let at = prodrome_fpl::fpl::parse_iso("2026-09-01T09:00:00")?;
//! let claim = Record::Claim {
//!     says: "the home stays warm".into(),
//!     prior: 500,
//!     why: "no evidence yet".into(),
//!     cells: vec!["mild".into()],
//!     rivals: vec![],
//!     delivers: 1000,
//! };
//! store::write(&s, event("warm", at, "tester", &claim)?)?;
//! let on = On { claim: "warm".into(), cell: "mild".into(), group: "g".into(), seeds: 1 };
//! let ratio = dialectic::scale::Step::written("5").expect("on the scale");
//! let read = Record::Reading { on, ratio, concerns: vec![] };
//! store::write(&s, event("a", at, "tester", &read)?)?;
//!
//! let tree = reading::tree(&*s.dag()?, None, &store::Trust::default())?;
//! let dialectic::Kind::Leaf(leaf) = &tree.claims["warm"].kind else { unreachable!() };
//! assert!((dialectic::belief::belief(leaf.prior.p, &leaf.evidence) - 5.0 / 6.0).abs() < 1e-12);
//! let _ = std::fs::remove_dir_all(&dir);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub mod belief;
pub mod bounds;
pub mod context;
pub mod finding;
pub mod grade;
pub mod news;
pub mod picture;
pub mod plan;
pub mod reading;
pub mod record;
pub mod rows;
pub mod scale;
pub mod schema;
pub mod score;
pub mod store;
pub mod weighed;
pub mod words;
pub mod worth;

/// Prints a term in Prodrome's grammar, as a store holds it.
pub use prodrome_fpl::fpl::print_term;
pub use reading::Error;
pub use record::{Claim, Evidence, Kind, Leaf, Tree};
pub use weighed::Weighed;
