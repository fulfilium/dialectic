//! A desk as the browser host reads it (`web/desktop.ts`): what Prosopon's example writes by hand for each desk. Every
//! value that crosses is JSON of the types of `tileshost.ts`.

/// `door!(Name, Desk)` exports `Name`, the browser's handle on a desk of type `Desk`, which has `new(address)`, the field
/// `stage` of a `tileshost::Stage`, and `name`, `around`, `standing`, `wanted` and `fetched`. The last argument says where
/// Home stands, from where the style sheet would put it. The crate that calls it needs `wasm-bindgen` and `serde_json`.
#[macro_export]
macro_rules! door {
    ($door:ident, $desk:ty, $home:expr) => {
        #[wasm_bindgen::prelude::wasm_bindgen]
        pub struct $door($desk);

        #[wasm_bindgen::prelude::wasm_bindgen]
        impl $door {
            /// `address` is the desktop's address that the document opens at.
            #[wasm_bindgen(constructor)]
            pub fn new(address: &str) -> $door {
                $door(<$desk>::new(address))
            }

            /// A `Front` in, and the address the entry takes out.
            pub fn arrives(
                &mut self,
                address: &str,
                before: Option<String>,
                front: &str,
            ) -> Result<String, wasm_bindgen::JsError> {
                let front = $crate::door::read(front)?;
                Ok(self.0.stage.arrives(address, before.as_deref(), front))
            }

            /// `stands` is a `HomeStands`.
            pub fn room(&mut self, w: u32, h: u32, stands: &str) -> Result<(), wasm_bindgen::JsError> {
                let home: fn(tileshost::HomeStands) -> tileshost::HomeStands = $home;
                let size = tiles::Size { w: tiles::Px(w), h: tiles::Px(h) };
                self.0.stage.room(size, home($crate::door::read(stands)?));
                Ok(())
            }

            /// A `Press` in, a `Step | null` out.
            pub fn pressed(&mut self, press: &str) -> Result<String, wasm_bindgen::JsError> {
                let press = $crate::door::read(press)?;
                $crate::door::written(&self.0.stage.pressed(&press))
            }

            /// A `Followed` out: the link `written` of the page `from`.
            pub fn followed(&self, from: &str, link: &str) -> Result<String, wasm_bindgen::JsError> {
                $crate::door::written(&self.0.stage.followed(from, link))
            }

            /// A `Touch` in, an `Answer` out.
            pub fn touched(&mut self, touch: &str) -> Result<String, wasm_bindgen::JsError> {
                let touch = $crate::door::read(touch)?;
                $crate::door::written(&self.0.stage.touched(&touch))
            }

            /// The `Drawing<Leaf>`.
            pub fn drawing(&self) -> Result<String, wasm_bindgen::JsError> {
                $crate::door::written(&self.0.stage.drawing())
            }

            /// What the page at `address` is called over its window.
            pub fn name(&self, address: &str) -> String {
                self.0.name(address)
            }

            /// What the page at `address` is told.
            pub fn around(&self, address: &str) -> Result<String, wasm_bindgen::JsError> {
                $crate::door::written(&self.0.around(address))
            }

            /// The `Standing` of the page in focus, which the line at the bottom is told.
            pub fn standing(&self) -> Result<String, wasm_bindgen::JsError> {
                $crate::door::written(&self.0.standing())
            }

            /// The flags of a `Fetch` for each store that is wanted and not yet asked for, as a list.
            pub fn wanted(&mut self, base: &str) -> Result<String, wasm_bindgen::JsError> {
                let wanted: Vec<_> =
                    self.0.wanted().into_iter().map(|store| $crate::door::Wanted { base, store }).collect();
                $crate::door::written(&wanted)
            }

            /// What a `Fetch` posted.
            pub fn fetched(&mut self, body: &str) -> Result<(), wasm_bindgen::JsError> {
                self.0.fetched($crate::door::read(body)?);
                Ok(())
            }
        }
    };
}

/// The flags of [`crate::Fetch`].
#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
#[derive(serde::Serialize)]
pub struct Wanted<'a> {
    pub base: &'a str,
    pub store: Option<String>,
}

#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub fn read<T: serde::de::DeserializeOwned>(json: &str) -> Result<T, wasm_bindgen::JsError> {
    serde_json::from_str(json).map_err(|e| wasm_bindgen::JsError::new(&e.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub fn written(value: &impl serde::Serialize) -> Result<String, wasm_bindgen::JsError> {
    serde_json::to_string(value).map_err(|e| wasm_bindgen::JsError::new(&e.to_string()))
}
