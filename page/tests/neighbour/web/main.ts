// The notebook's page: its own page and the claims' on one desktop (`prosopon/desktop.ts`). It takes the fetching of a
// store from `dialectic-app` (`app/web`), which the build puts beside this file.

import desktop from "../prosopon/desktop"
import { filmed } from "./films"
import looks from "./looks"
import { stores } from "./stores"
import init, { BarPage, ClaimsPage, ClaimsStore, NotesDesk, NotesPage, running_kept } from "./notes.js"
import type { Leaf } from "./notes.js"

await init({ module_or_path: new URL("./notes_bg.wasm", import.meta.url) })

const key = looks.key()
const mounted = await desktop.mount<Leaf, NotesDesk>({
  Door: NotesDesk,
  Bar: BarPage,
  running_kept,
  key,
  fragments: desktop.fragments.path,
  wants: stores(ClaimsStore),
  page: leaf => (leaf.type === "Notes" ? { Page: NotesPage } : filmed(ClaimsPage)),
})
looks.shared(key, mounted)
