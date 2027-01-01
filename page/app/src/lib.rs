//! The claims of a dialectic store as an application on a desktop of windows (`tiles`): what we believe, why, and what to
//! test next. This crate holds no page of its own.
//!
//! A [`Page`] is a place. [`Claims`] is the data, and gives what a desktop asks of a place: its name, the things of a list,
//! and what the page says ([`Claims::sheet`]). [`Shown`] is the program that draws that, and [`Fetch`] the one that
//! fetches a store. A program puts the application beside its own with `tileshost::Applications`.
#![forbid(unsafe_code)]

mod bar;
mod claims;
pub mod door;
mod fetch;
mod place;
mod sheet;
mod shown;

pub use bar::{Bar, Does};
pub use claims::{Came, Claims, Fetched};
pub use fetch::Fetch;
pub use place::{Kind, Page, Reader, Sight};
pub use sheet::{Band, Belief, End, Level, Part, Row, Sheet, To};
pub use shown::Shown;
