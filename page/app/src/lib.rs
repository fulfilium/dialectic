//! The claims of a dialectic store as an application on a desktop of windows (`tiles`): what we found, what we believe,
//! why, and what to test next. This crate holds no page of its own.
//!
//! A [`Page`] is a place. [`Claims`] is the data, and gives what a desktop asks of a place: its name, the things of a list,
//! and what the page says ([`Claims::sheet`]). [`Shown`] is the program that draws that, and [`Fetch`] the one that
//! fetches a store. A program puts the application beside its own with `tileshost::Applications`.
#![forbid(unsafe_code)]

mod claims;
mod fetch;
mod place;
mod sheet;
mod shown;

pub use claims::{Came, Claims, Fetched};
pub use fetch::{Fetch, wanted};
pub use place::{Kind, Page, Reader, Sight};
pub use sheet::{Band, Bar, Belief, End, Level, Part, Row, Sheet, To};
pub use shown::Shown;
