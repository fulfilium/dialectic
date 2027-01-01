// The notebook's page: its own page and the claims' on one desktop. It takes the desktop's glue and the fetching of a
// store from `dialectic-app` (`app/web`), which the build puts beside this file.

import effects from "../prosopon/effects"
import type { Answer } from "../wire/generated/viewtree"
import { address, desktop } from "./desktop"
import { stores } from "./stores"
import init, { BarPage, ClaimsPage, ClaimsStore, NotesDesk, NotesPage, running_kept } from "./notes.js"
import type { Leaf } from "./notes.js"

await init({ module_or_path: new URL("./notes_bg.wasm", import.meta.url) })

const read = (url: string): Promise<Answer> =>
  effects.heard(fetch(url, { credentials: "omit", referrerPolicy: "no-referrer" }), async r =>
    r.ok
      ? { type: "Done", body: new Uint8Array(await r.arrayBuffer()) }
      : { type: "Refused", status: r.status, words: `${url}: HTTP ${r.status}` },
  )

const desk = new NotesDesk(address(location.hash))
await desktop<Leaf>({
  desk,
  running_kept,
  Bar: BarPage,
  stores: stores({ desk, Store: ClaimsStore, read }),
  program: (leaf, page) => {
    const told = (): object => JSON.parse(desk.around(page))
    return { Page: leaf.type === "Notes" ? NotesPage : ClaimsPage, flags: told, around: told }
  },
})
