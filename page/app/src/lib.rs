//! The desk of a research project as an application on a desktop of windows (`tiles`): what is new, what we found, what we
//! believe and why, and what runs, each read from a dialectic store (docs/desk.md). This crate holds no page of its own.
//!
//! A [`Page`] is a place. [`Claims`] is the data, and gives what a desktop asks of a place: its name, the things of a list,
//! and what the page says ([`Claims::sheet`]). [`Shown`] is the program that draws that, and [`Fetch`] the one that
//! fetches a store. A program puts the application beside its own with `tileshost::Applications`.
#![forbid(unsafe_code)]

mod claims;
mod fetch;
mod looks;
mod place;
mod sheet;
mod shown;

pub use claims::{Came, Claims, Fetched, Posted};
pub use fetch::{Fetch, wanted};
pub use looks::Looks;
pub use place::{Kind, Page, Reader, Sight};
pub use sheet::{Band, Belief, Cut, End, Found, Level, Part, Row, Sheet, Sought, To, Value};
pub use shown::Shown;
