// The page: Prosopon's plain mount over the program (`page/src`) and the one port it needs, which fetches a store's files with
// no credentials from the host the address names.

import effects from "../prosopon/effects"
import plain from "../prosopon/plain"
import sources from "../prosopon/sources"
import type { Answer } from "../wire/generated/viewtree"
import init, { DialecticPage } from "./page.js"

// The directory the page is served from, whose `store/` an address that names no store means.
const base = new URL(".", location.href).href

// The files of that store where the page carries them (`carry.mjs`), each file's text by its path: a host may not serve
// thousands of files.
const carried: Readonly<Record<string, string>> = JSON.parse(document.getElementById("carried")?.textContent ?? "{}")

const stored = (url: string): Promise<Answer> => {
  const text = url.startsWith(base) ? carried[url.slice(base.length)] : undefined
  return text === undefined ? fetched(url) : Promise.resolve({ type: "Done", body: new TextEncoder().encode(text) })
}

const fetched = (url: string): Promise<Answer> =>
  effects.heard(fetch(url, { credentials: "omit", referrerPolicy: "no-referrer" }), async r =>
    r.ok
      ? { type: "Done", body: new Uint8Array(await r.arrayBuffer()) }
      : { type: "Refused", status: r.status, words: `${url}: HTTP ${r.status}` },
  )

await init({ module_or_path: new URL("./page_bg.wasm", import.meta.url) }).catch((e: unknown) => {
  document.body.textContent = `This page could not start: ${String(e)}`
  throw e
})

plain.mount({
  page: "dialectic",
  flags: () => JSON.stringify({ base, hash: location.hash }),
  make: flags => new DialecticPage(flags),
  ports: { read: stored },
  address: sources.address,
})
