// The page: Prosopon's plain mount over the program (`page/src`) and the one port it needs, which fetches a store's files with
// no credentials from the host the address names.

import plain from "../prosopon/plain"
import sources from "../prosopon/sources"
import type { Answer } from "../wire/generated/viewtree"
import init, { DialecticPage } from "./page.js"

type Context = { readonly base: string; readonly hash: string }

const stored = (url: string): Promise<Answer> =>
  fetch(url, { credentials: "omit", referrerPolicy: "no-referrer" }).then(
    async (r): Promise<Answer> =>
      r.ok
        ? { type: "Done", body: new Uint8Array(await r.arrayBuffer()) }
        : { type: "Refused", status: r.status, words: `${url}: HTTP ${r.status}` },
    (e: unknown): Answer => ({ type: "Refused", status: 0, words: `${url}: ${String(e)}` }),
  )

await init({ module_or_path: new URL("./page_bg.wasm", import.meta.url) })

// The directory the page is served from, whose `store/` an address that names no store means.
const base = new URL(".", location.href).href

plain.mount<never, never, Context>({
  page: "dialectic",
  flags: () => JSON.stringify({ base, hash: location.hash }),
  make: flags => new DialecticPage(flags),
  ports: { read: stored },
  surroundings: { input: () => ({ type: "Context", base, hash: location.hash }), hear: [sources.hashchange] },
})
