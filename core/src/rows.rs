//! An ordered list, told by claim (docs/design.typ, "A row is a claim").
//!
//! A list of tests or of steps names one claim many times. Told by claim, each claim stands once, where its first row
//! stood, and holds its rows in their order. So the order of the claims is the order of their first rows: a claim is as
//! urgent as its most urgent test, and as recent as the last step of its belief. Nothing is lost: the rows of all the
//! claims are the rows of the list.

use std::collections::BTreeMap;

use crate::belief::Moved;

/// The rows of one claim, of which there is at least one.
#[derive(Clone, Debug, PartialEq)]
pub struct Of<T> {
    /// The claim's name.
    pub claim: String,
    /// Its first row in the list, which gives the claim its place.
    pub first: T,
    /// Its other rows, in the order of the list.
    pub rest: Vec<T>,
}

/// `rows`, each with the name of its claim, told by claim.
pub fn by_claim<T>(rows: impl IntoIterator<Item = (String, T)>) -> Vec<Of<T>> {
    let mut told: Vec<Of<T>> = Vec::new();
    let mut places: BTreeMap<String, usize> = BTreeMap::new();
    for (claim, row) in rows {
        match places.get(&claim) {
            Some(place) => told[*place].rest.push(row),
            None => {
                places.insert(claim.clone(), told.len());
                told.push(Of { claim, first: row, rest: Vec::new() });
            }
        }
    }
    told
}

impl<T> Of<T> {
    /// Its rows, in the order of the list.
    pub fn rows(&self) -> impl Iterator<Item = &T> {
        std::iter::once(&self.first).chain(&self.rest)
    }
}

/// The steps of one belief, the latest first.
impl Of<Moved> {
    /// The belief before the earliest step.
    pub fn from(&self) -> f64 {
        self.rest.last().unwrap_or(&self.first).from
    }

    /// The belief after the latest step.
    pub fn to(&self) -> f64 {
        self.first.to
    }
}
