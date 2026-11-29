//! Dialectic keeps a research project's claims, predictions and evidence as data, and computes from them each claim's
//! belief, its confidence, its usefulness to a goal, and the price of a test (docs/design.typ).
//!
//! - Belief is a probability: a recorded prior updated by Bayes' rule in log-odds, each piece of evidence a likelihood
//!   ratio against a named rival (`belief`). Evidence from one group of runs counts once in each direction. A parent
//!   claim's belief is the Fréchet interval over its parts, with a point only where correlations are marked (`bounds`).
//! - Confidence is GRADE's rating, computed from the record and reported in the IPCC's words (`grade`, `scale`).
//! - Usefulness and price are Prodrome terms in FPL, read by Prodrome's evaluator (`worth`).
//! - Forecasts implied by registered predictions are scored by Brier's rule against the base rate (`score`).
//!
//! ```
//! let tree = dialectic::read(r#"
//!     [claim.warm]
//!     says = "the home stays warm"
//!     prior = 0.5
//!     prior_by = "a tester"
//!     prior_why = "no evidence yet"
//!     cells = ["mild"]
//!     delivers = 1.0
//!     evidence = [{ kind = "reading", id = "a", cell = "mild", group = "g", ratio = 5 }]
//!
//!     [goal]
//!     all = ["warm"]
//! "#).unwrap();
//! let dialectic::Kind::Leaf(leaf) = &tree.claims["warm"].kind else { unreachable!() };
//! assert!((dialectic::belief::belief(leaf.prior.p, &leaf.evidence) - 5.0 / 6.0).abs() < 1e-12);
//! ```

pub mod belief;
pub mod bounds;
pub mod grade;
pub mod read;
pub mod record;
pub mod scale;
pub mod score;
pub mod worth;

/// Prints a term in Prodrome's grammar, as a store would hold it.
pub use prodrome_fpl::fpl::print_term;
pub use read::{Error, read};
pub use record::{Claim, Evidence, Kind, Leaf, Tree};
