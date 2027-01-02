//! The store: a Prodrome store on disk at dialectic's schema, the one way a record is written into it, and the trust a
//! reader puts in its writers (docs/design.typ, "Records in a store").
//!
//! A record is one event, appended under its writer's actor over the heads of its entity, so its object rests on what
//! its writer held of that entity: an outcome rests on its prediction's registration, and the history shows which came
//! first. A run names the objects of the registrations it tests, which exist only once they are written.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use prodrome_dag::dag::Dag;
use prodrome_dag::policy::{Everything, Policy, Standing};
use prodrome_data::event::{Actor, Envelope, Hash};
use prodrome_data::husk::Sender;
use prodrome_data::instant::instant_of;
use prodrome_data::schema::Schema;
use prodrome_declared::Declared;
use prodrome_fpl::fpl::Instant;
use prodrome_store::store::{EventStore, Overlay, Replica};

use crate::reading::{ENDED, Error, FILMED, MEASURED, checked, stands};
use crate::record::{Measure, Said};
use crate::schema::{declaration, form};

/// The history a store holds: its objects, as a DAG.
pub type History = Dag<Declared>;

/// A store on disk at dialectic's schema.
pub type Store = EventStore<Declared, Everything>;

/// The file beside a store's objects that holds the text of its schema, whose SHA-256 is the schema's name.
pub const SCHEMA_FILE: &str = "schema.py";

fn error(e: impl ToString) -> Error {
    Error(e.to_string())
}

/// The store whose directory is `dir`.
pub fn open(dir: impl Into<PathBuf>) -> Store {
    EventStore::at(dir, Everything, declaration().clone())
}

/// The history that a store's objects make, each given as its name and its print, for a program that has no disk. An object
/// that does not hash to its name, that does not parse, or that rests on one left out is left out, and the second answer
/// is how many are.
pub fn history(prints: impl IntoIterator<Item = (Hash, Vec<u8>)>) -> (History, usize) {
    let prints: Vec<_> = prints.into_iter().map(|(name, print)| (name, Ok(print))).collect();
    let given = prints.len();
    let held = Dag::from_prints(declaration(), prints, Sender::Stranger).interior();
    let left_out = given - held.held().count();
    (held, left_out)
}

/// What `heads` and everything they rest on make of `history`: the store as it stood when they were its heads. A name
/// that `history` does not hold adds nothing.
pub fn below(history: &History, heads: impl IntoIterator<Item = Hash>) -> History {
    let under = history.closure(heads);
    let objects = under.into_iter().filter_map(|name| Some((name, history.get(&name)?.clone())));
    objects.collect()
}

/// Begins a store in `dir`, labelled by the directory's last component, and writes its schema beside its objects;
/// answers the genesis's name.
///
/// # Errors
///
/// The directory already holds a store, or cannot be written.
pub fn init(dir: &Path) -> Result<Hash, Error> {
    let label = dir.file_name().and_then(|n| n.to_str()).ok_or_else(|| error("a store needs a directory name"))?;
    let genesis = open(dir).init(label).map_err(error)?;
    std::fs::write(dir.join(SCHEMA_FILE), form().print()).map_err(error)?;
    Ok(genesis)
}

/// The instants from that of `written` on at which a record of `dag` is dated that a check of `written` must read.
///
/// A record of a run is checked against the other records of its run and against objects that no instant hides, and no other
/// record is checked against it. So only the instants of its own run can refuse it, where a store of many runs has
/// thousands of others.
fn instants(dag: &Dag<Declared>, written: &Declared) -> BTreeSet<Instant> {
    let of_run = matches!(written.constructor(), "Launched" | ENDED | MEASURED | FILMED);
    let events = dag.held().filter_map(|(_, object)| object.event());
    let read = events.filter(|event| !of_run || event.key() == written.key()).map(|event| instant_of(event.at()));
    read.filter(|t| *t >= instant_of(written.at())).collect()
}

/// Appends `event` to `store` when every reading from its instant on still builds, and answers its object's name.
///
/// The check reads every writer as trusted: what a record may say does not depend on its reader. A reading that already
/// failed before the write, with the same refusal, does not block it, so that a write can settle a conflict.
///
/// # Errors
///
/// The store's refusals (a phase that would go back, an actor name that is not one), and the reading's.
pub fn write(store: &Store, event: Declared) -> Result<Hash, Error> {
    let before = store.dag().map_err(error)?;
    let overlay = Overlay::new(store);
    let name = overlay.append(event.clone()).map_err(error)?;
    let after = overlay.held().map_err(error)?.dag;
    for t in instants(&after, &event) {
        let Err(refusal) = checked(&after, Some(t), &Everything) else { continue };
        if checked(&before, Some(t), &Everything).err().as_ref() != Some(&refusal) {
            return Err(refusal);
        }
    }
    overlay.flush().map_err(error)?;
    Ok(name)
}

/// The object of the registration of the prediction `name`, for a run that tests it.
pub fn registration(dag: &Dag<Declared>, name: &str) -> Option<Hash> {
    dag.held().find_map(|(hash, object)| match object {
        Envelope::Change(change)
            if change.event.constructor() == "Predicted" && change.event.key().as_ref() == name =>
        {
            Some(*hash)
        }
        _ => None,
    })
}

/// The objects of the measurements of `run` named `quantity` that stand, for one that replaces them. Where the quantity
/// stands on several things, they are those on `on`.
pub fn standing(dag: &Dag<Declared>, run: &str, quantity: &str, on: &str) -> Result<Vec<Hash>, Error> {
    let changes = dag.held().filter_map(|(hash, object)| Some((*hash, object.event()?)));
    let of_run = changes.filter(|(_, event)| event.key().as_ref() == run && event.constructor() == MEASURED);
    let named: Vec<(Hash, Measure)> =
        stands(run, of_run.collect(), dag)?.into_iter().filter(|(_, of)| of.quantity.as_str() == quantity).collect();
    let things: BTreeSet<&Said> = named.iter().map(|(_, of)| &of.on).collect();
    let several = things.len() > 1;
    Ok(named.iter().filter(|(_, of)| !several || of.on.as_str() == on).map(|(hash, _)| *hash).collect())
}

/// A reader's trust: the actors whose readings of results it takes as claims.
///
/// An untrusted actor's end of a run, measurement, film, outcome, recall, reading, paper, lineage, pool, tuned, indirect, uninformative or most mark claims: it is kept and
/// shown, and it moves no belief in the confirmed reading. A lineage joins groups, a pool joins cells, a tuned mark
/// discounts a prediction, an indirect mark takes a cell out of the claim's tested pools and an uninformative mark takes a
/// prediction's ratio to 1, a most mark changes how a claim's pools are counted, and each can move a belief toward a conclusion, so each is read as a result is. What an actor states before a result (a
/// claim, a registered prediction, a run, the goal) binds whoever wrote it, because the result checks it and its
/// forecast is scored.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trust {
    untrusted: BTreeSet<Actor>,
}

impl Trust {
    /// Trust in every writer but `untrusted`.
    pub fn except(untrusted: impl IntoIterator<Item = Actor>) -> Trust {
        Trust { untrusted: untrusted.into_iter().collect() }
    }

    /// The writers it does not trust.
    pub fn untrusted(&self) -> &BTreeSet<Actor> {
        &self.untrusted
    }
}

impl Policy<Declared> for Trust {
    fn standing(&self, _object: &Hash, event: &Declared) -> Standing {
        let result = matches!(
            event.constructor(),
            "Settled"
                | "Counted"
                | "Recalled"
                | "Observed"
                | "Cited"
                | "Chained"
                | "Pooled"
                | "Tuned"
                | "Indirect"
                | "Uninformative"
                | "Most"
                | "Voided"
                | "Ended"
                | "Measured"
                | "Filmed"
        );
        if result && self.untrusted.contains(event.actor()) { Standing::Claims } else { Standing::Binds }
    }

    fn confirms(&self, _object: &Hash, event: &Declared) -> bool {
        !self.untrusted.contains(event.actor())
    }
}
