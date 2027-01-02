//! A page to try the design of the research desk on (`desk/DESIGN.md`). It stands on Prosopon's desktop of windows and is
//! written once for two projects, each of them one file: this repository, and an invented one with drawings.
#![forbid(unsafe_code)]

mod desk;
mod draw;
mod page;
mod sheet;
mod shown;

pub use desk::{Act, Desk, Invented, Real};
pub use page::Page;
pub use shown::Shown;

#[cfg(target_arch = "wasm32")]
mod door {
    tileshost::door!(RealDesk = crate::Desk<crate::Real>);
    tileshost::door!(InventedDesk = crate::Desk<crate::Invented>);
    viewtree::export_element!(TrialPage = crate::Shown);
    viewtree::export_element!(TrialBar = tileshost::Bar<crate::Act>);
}
