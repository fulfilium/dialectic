//! A dialectic store in a browser: what we found, what we believe, why, and what to test next (AGENTS.md, "Rules for
//! the page"). It is the application of `dialectic-app` alone on a desktop of windows. The address is the whole state.
#![forbid(unsafe_code)]

mod desk;

pub use desk::{Desk, RULES};

#[cfg(target_arch = "wasm32")]
mod browser {
    use crate::Desk;

    viewtree::export_element!(DialecticPage = dialectic_app::Shown);
    viewtree::export_element!(DialecticStore = dialectic_app::Fetch);
    viewtree::export_element!(DialecticBar = tileshost::Bar<prosopon::Never>);
    tileshost::door!(DialecticDesk = Desk);

    #[wasm_bindgen::prelude::wasm_bindgen]
    impl DialecticDesk {
        /// The flags of a `Fetch` for each store that is wanted and not yet asked for, as a list.
        pub fn wanted(&mut self, base: &str) -> String {
            dialectic_app::wanted(base, self.0.desk_mut().wanted())
        }
    }
}
