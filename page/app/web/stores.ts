// Fetches the stores that a desk wants, each by a program of its own (`dialectic_app::Fetch`) that draws nothing. A
// store's files are fetched with no credentials from the host the address names.

import effects from "../prosopon/effects"
import plain from "../prosopon/plain"
import type { Program } from "../prosopon/program"
import type { Answer } from "../wire/generated/viewtree"

// The directory the page is served from, whose `store/` an address that names no store means.
const base = new URL(".", location.href).href

// The files of that store where the document carries them (`carry.mjs`), each file's text by its path: a host may not
// serve thousands of files.
const carried = (): Readonly<Record<string, string>> => JSON.parse(document.getElementById("carried")?.textContent ?? "{}")

const fetched = (url: string): Promise<Answer> =>
  effects.heard(fetch(url, { credentials: "omit", referrerPolicy: "no-referrer" }), async r =>
    r.ok
      ? { type: "Done", body: new Uint8Array(await r.arrayBuffer()) }
      : { type: "Refused", status: r.status, words: `${url}: HTTP ${r.status}` },
  )

export const stores = (of: {
  readonly desk: { wanted(base: string): string; fetched(body: string): void }
  readonly Store: new (flags: string) => Program
}) => {
  const files = carried()
  const read = (url: string): Promise<Answer> => {
    const text = url.startsWith(base) ? files[url.slice(base.length)] : undefined
    return text === undefined ? fetched(url) : Promise.resolve({ type: "Done", body: new TextEncoder().encode(text) })
  }
  return (): Promise<void> =>
    Promise.all(
      (JSON.parse(of.desk.wanted(base)) as readonly object[]).map(
        wanted =>
          new Promise<void>(done => {
            const root = Object.assign(document.createElement("div"), { hidden: true })
            document.body.append(root)
            plain.mount({
              page: "store",
              root,
              make: flags => new of.Store(flags),
              flags: () => JSON.stringify(wanted),
              ports: {
                read,
                post: async (_, body) => {
                  of.desk.fetched(JSON.stringify(body))
                  done()
                  return effects.done(null)
                },
              },
            })
          }),
      ),
    ).then(() => {})
}
