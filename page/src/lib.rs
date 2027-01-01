//! A dialectic store in a browser: what we believe, why, and what to test next (AGENTS.md, "Rules for the page"). It is
//! the application of `dialectic-app` alone on a desktop of windows. The address is the whole state.
#![forbid(unsafe_code)]

mod desk;

pub use desk::{Desk, RULES};

#[cfg(target_arch = "wasm32")]
mod browser {
    use crate::Desk;

    viewtree::export_element!(DialecticPage = dialectic_app::Shown);
    viewtree::export_element!(DialecticStore = dialectic_app::Fetch);
    viewtree::export_element!(DialecticBar = dialectic_app::Bar);

    // One application alone has no Home, wherever the style sheet would place one.
    dialectic_app::door!(DialecticDesk, Desk, |_| tileshost::HomeStands::Nowhere);
}
