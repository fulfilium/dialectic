// The notebook's page: its own page and the claims' on one desktop. It takes the desktop's glue and the fetching of a
// store from `dialectic-app` (`app/web`), which the build puts beside this file.

import { address, desktop } from "./desktop"
import { stores } from "./stores"
import init, { BarPage, ClaimsPage, ClaimsStore, NotesDesk, NotesPage, running_kept } from "./notes.js"
import type { Leaf } from "./notes.js"

await init({ module_or_path: new URL("./notes_bg.wasm", import.meta.url) })

const desk = new NotesDesk(address(location.hash))
await desktop<Leaf>({
  desk,
  running_kept,
  Bar: BarPage,
  stores: stores({ desk, Store: ClaimsStore }),
  program: (leaf, page) => {
    const told = (): object => JSON.parse(desk.around(page))
    return { Page: leaf.type === "Notes" ? NotesPage : ClaimsPage, flags: told, around: told }
  },
})
